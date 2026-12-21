// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/representation-change-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_ne, v8_fatal};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::TruncateKind;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    Float64Matcher, Int32Matcher, Int64Matcher, NumberMatcher, Uint32Matcher, ValueMatcher,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpEqualToF32, OpHash, OpHashF32, op_parameter};
use crate::src::compiler::representation_change::RepresentationChanger;
use crate::src::compiler::simplified_operator::check_minus_zero_parameters_of;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TypeCheckKind, UseInfo};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::zone::zone::Zone;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq, check_float_eq};
use crate::test_::unittests::compiler::graph_and_builders::GraphAndBuilders;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_representation_change_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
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
pub struct RepresentationChangerTester {
    pub base_graph_and_builders: GraphAndBuilders,
    pub base_js_heap_broker_test_base: JSHeapBrokerTestBase,
    pub isolate: Ptr<Isolate>,
    pub javascript: JSOperatorBuilder,
    pub jsgraph: JSGraph,
    pub changer: RepresentationChanger,
}

rt::derives!(RepresentationChangerTester, base_graph_and_builders: GraphAndBuilders);

impl RepresentationChangerTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.jsgraph.destroy();
        rt::base_after!(self.p(), GraphAndBuilders, JSHeapBrokerTestBase).destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, num_parameters: i32) {
        GraphAndBuilders::construct(self, zone);
        rt::base_after!(self.p(), GraphAndBuilders, JSHeapBrokerTestBase).construct(isolate, zone);
        self.m().isolate = isolate;
        self.javascript.construct(zone);
        self.jsgraph.construct(
            isolate,
            self.main_graph,
            self.main_common.p(),
            self.javascript.p(),
            self.main_simplified.p(),
            self.main_machine.p(),
        );
        self.changer.construct(
            self.jsgraph.p(),
            rt::base_after!(self.p(), GraphAndBuilders, JSHeapBrokerTestBase).broker(),
            Ptr::null(),
        );
        let s = self.graph().new_node_2(self.common().start(num_parameters));
        self.graph().set_start(s);
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.main_graph }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.main_common.p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph.p() }

    #[inline]
    pub unsafe fn changer(&self) -> Ptr<RepresentationChanger> { self.changer.p() }

    /// TODO(titzer): use ValueChecker / ValueUtil
    #[inline]
    pub unsafe fn check_int32_constant(&self, n: Ptr<Node>, expected: i32) {
        let m = Int32Matcher::new(n);
        check!(m.base.has_resolved_value_2(), c"m.HasResolvedValue()");
        check_eq!(
            expected,
            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m),
            c"expected == m.ResolvedValue()"
        );
    }

    #[inline]
    pub unsafe fn check_int64_constant(&self, n: Ptr<Node>, expected: isize) {
        let m = Int64Matcher::new(n);
        check!(
            ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m),
            c"m.HasResolvedValue()"
        );
        check_eq!(
            expected,
            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m),
            c"expected == m.ResolvedValue()"
        );
    }

    #[inline]
    pub unsafe fn check_uint32_constant(&self, n: Ptr<Node>, expected: u32) {
        let m = Uint32Matcher::new(n);
        check!(m.base.has_resolved_value_2(), c"m.HasResolvedValue()");
        let _cmp = expected == *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m);
        rt::check!(_cmp, v8_fatal, c"static_cast<int>(expected) == static_cast<int>(m.ResolvedValue())");
    }

    #[inline]
    pub unsafe fn check_float64_constant(&self, n: Ptr<Node>, expected: f64) {
        let m = Float64Matcher::new(n);
        check!(m.has_resolved_value(), c"m.HasResolvedValue()");
        check_double_eq!(expected, m.scalar_value(), c"DoubleWrapper(expected) == DoubleWrapper(m.ScalarValue())");
    }

    #[inline]
    pub unsafe fn check_float32_constant(&self, n: Ptr<Node>, expected: f32) {
        let _cmp = matches!(n.opcode(), IrOpcodeValue::Float32Constant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kFloat32Constant == n->opcode()");
        let fval = *op_parameter::<f32, OpEqualToF32, OpHashF32>(n.op());
        check_float_eq!(expected, fval, c"FloatWrapper(expected) == FloatWrapper(fval)");
    }

    #[inline]
    pub unsafe fn check_number_constant(&self, n: Ptr<Node>, expected: f64) {
        let m = NumberMatcher::new(n);
        let _cmp = matches!(n.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == n->opcode()");
        check!(
            ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m),
            c"m.HasResolvedValue()"
        );
        check_double_eq!(
            expected,
            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m),
            c"DoubleWrapper(expected) == DoubleWrapper(m.ResolvedValue())"
        );
    }

    #[inline]
    pub unsafe fn parameter(&self, index: i32) -> Ptr<Node> {
        let n = self.graph().new_node_with_node(self.common().parameter(index, Ptr::null()), self.graph().start());
        NodeProperties::set_type(n, Type::any());
        n
    }

    #[inline]
    pub unsafe fn return_(&self, input: Ptr<Node>) -> Ptr<Node> {
        let n = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            self.jsgraph().int32_constant(0),
            input,
            self.graph().start(),
            self.graph().start(),
        );
        n
    }

    #[inline]
    pub unsafe fn check_type_error(&self, from: MachineRepresentation, from_type: Type, to: MachineRepresentation) {
        self.changer().m().testing_type_errors = true;
        self.changer().m().type_error = false;
        let n = self.parameter(0);
        let use_ = self.return_(n);
        let c = self.changer().get_representation_for(
            n,
            from,
            from_type,
            use_,
            UseInfo::new(to, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        check!(self.changer().type_error, c"changer()->type_error_");
        check_eq!(n, c, c"n == c");
    }

    #[inline]
    pub unsafe fn check_nop(&self, from: MachineRepresentation, from_type: Type, to: MachineRepresentation) {
        let n = self.parameter(0);
        let use_ = self.return_(n);
        let c = self.changer().get_representation_for(
            n,
            from,
            from_type,
            use_,
            UseInfo::new(to, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        check_eq!(n, c, c"n == c");
    }
}

impl rt::Destroy for RepresentationChangerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepresentationChangerTester) { RepresentationChangerTester::destroy(&*this) }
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
    pub base: TestWithIsolateAndZone,
}

rt::derives!(RepresentationChangeTest, base: TestWithIsolateAndZone);

impl RepresentationChangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn check_change(
        &self,
        expected: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        use_info: UseInfo,
    ) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(local_zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"CheckChange".p()));
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), local_zone, 0));
        let n = r.parameter(0);
        let use_ = r.return_(n);
        let c = r.changer().get_representation_for(n, from, from_type, use_, use_info);
        check_ne!(c, n, c"c != n");
        check_eq!(expected, c.opcode(), c"expected == c->opcode()");
        check_eq!(n, c.input_at(0), c"n == c->InputAt(0)");
        if matches!(
            expected,
            IrOpcodeValue::CheckedFloat64ToInt32
                | IrOpcodeValue::CheckedFloat64ToInt64
                | IrOpcodeValue::CheckedTaggedToInt64
        ) {
            let mode: CheckForMinusZeroMode = if from_type.maybe(Type::minus_zero()) {
                use_info.minus_zero_check()
            } else {
                CheckForMinusZeroMode::DontCheckForMinusZero
            };
            check_eq!(
                mode,
                check_minus_zero_parameters_of(c.op()).mode(),
                c"mode == CheckMinusZeroParametersOf(c->op()).mode()"
            );
        } else if matches!(expected, IrOpcodeValue::TruncateFloat64ToInt64) {
            check!(
                matches!(
                    *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(c.op()),
                    TruncateKind::ArchitectureDefault
                ),
                c"TruncateKind::kArchitectureDefault == OpParameter<TruncateKind>(c->op())"
            );
        }
    }

    #[inline]
    pub unsafe fn check_change_machine_representation(
        &self,
        expected: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        self.check_change(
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
        &self,
        expected2: IrOpcodeValue,
        expected1: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
        use_info: UseInfo,
    ) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(local_zone = Zone::construct(TestWithIsolate::i_isolate(self).allocator(), c"CheckTwoChanges".p()));
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), local_zone, 0));
        let n = r.parameter(0);
        let use_ = r.return_(n);
        let c1 = r.changer().get_representation_for(n, from, from_type, use_, use_info);
        check_ne!(c1, n, c"c1 != n");
        check_eq!(expected1, c1.opcode(), c"expected1 == c1->opcode()");
        if matches!(expected1, IrOpcodeValue::CheckedFloat64ToInt32 | IrOpcodeValue::CheckedFloat64ToInt64) {
            let mode: CheckForMinusZeroMode = if from_type.maybe(Type::minus_zero()) {
                use_info.minus_zero_check()
            } else {
                CheckForMinusZeroMode::DontCheckForMinusZero
            };
            check_eq!(
                mode,
                check_minus_zero_parameters_of(c1.op()).mode(),
                c"mode == CheckMinusZeroParametersOf(c1->op()).mode()"
            );
        } else if matches!(expected1, IrOpcodeValue::TruncateFloat64ToInt64) {
            check!(
                matches!(
                    *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(c1.op()),
                    TruncateKind::ArchitectureDefault
                ),
                c"TruncateKind::kArchitectureDefault == OpParameter<TruncateKind>(c1->op())"
            );
        }
        let c2 = c1.input_at(0);
        check_ne!(c2, n, c"c2 != n");
        check_eq!(expected2, c2.opcode(), c"expected2 == c2->opcode()");
        check_eq!(n, c2.input_at(0), c"n == c2->InputAt(0)");
    }

    #[inline]
    pub unsafe fn check_two_changes(
        &self,
        expected2: IrOpcodeValue,
        expected1: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        self.check_two_changes_with_use_info(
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
        &self,
        expected: IrOpcodeValue,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
        use_info: UseInfo,
    ) {
        self.check_change(expected, from, from_type, use_info);
    }

    #[inline]
    pub unsafe fn test_minus_zero_check(&self, expected: IrOpcodeValue, from_type: Type) {
        self.check_change(
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed_small_as_word32(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        self.check_change(
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed_small_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change(
            expected,
            MachineRepresentation::Float64,
            from_type,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        self.check_change(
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
        type_info: ptr::null(),
        slots: RepresentationChangeTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestBoolToBitConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestBoolToBitConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestBoolToBitConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let true_node = r.jsgraph().true_constant().to_node_ptr();
        let true_use = r.return_(true_node);
        let true_bit = r.changer().get_representation_for(
            true_node,
            MachineRepresentation::Tagged,
            Type::none(),
            true_use,
            UseInfo::new(MachineRepresentation::Bit, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        r.check_int32_constant(true_bit, 1);
        let false_node = r.jsgraph().false_constant().to_node_ptr();
        let false_use = r.return_(false_node);
        let false_bit = r.changer().get_representation_for(
            false_node,
            MachineRepresentation::Tagged,
            Type::none(),
            false_use,
            UseInfo::new(MachineRepresentation::Bit, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
        );
        r.check_int32_constant(false_bit, 0);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"BoolToBit_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 235)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 235), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 235), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestBoolToBitConstantTest>(TestFactoryImpl::<RepresentationChangeTestBoolToBitConstantTest>::new_representation_change_test_bool_to_bit_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestBoolToBitConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_BOOL_TO_BIT_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestBoolToBitConstantTestVtable {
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
pub struct RepresentationChangeTestToTaggedConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestToTaggedConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestToTaggedConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let n = r.jsgraph().constant_no_hole(i);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_number_constant(c, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let n = r.jsgraph().constant_no_hole(i as f64);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_number_constant(c, i as f64);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let n = r.jsgraph().constant_no_hole(i as f64);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_number_constant(c, i as f64);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_tagged_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToTagged_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 253), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestToTaggedConstantTest>(TestFactoryImpl::<RepresentationChangeTestToTaggedConstantTest>::new_representation_change_test_to_tagged_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestToTaggedConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TO_TAGGED_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestToTaggedConstantTestVtable {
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
pub struct RepresentationChangeTestToFloat64ConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestToFloat64ConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestToFloat64ConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let n = r.jsgraph().constant_no_hole(i);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_float64_constant(c, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let n = r.jsgraph().constant_no_hole(i as f64);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_float64_constant(c, i as f64);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let n = r.jsgraph().constant_no_hole(i as f64);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_float64_constant(c, i as f64);
        }
        let n = r.jsgraph().constant_no_hole(0.0);
        let use_ = r.return_(n);
        let c = r.changer().get_representation_for(
            n,
            MachineRepresentation::Word64,
            Type::range_f64(0.0, 0.0, r.zone()),
            use_,
            UseInfo::new(
                MachineRepresentation::Float64,
                Truncation::none(),
                TypeCheckKind::None,
                FeedbackSource::new(),
            ),
        );
        r.check_float64_constant(c, 0.0);
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_float64_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToFloat64_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 284), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestToFloat64ConstantTest>(TestFactoryImpl::<RepresentationChangeTestToFloat64ConstantTest>::new_representation_change_test_to_float64_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestToFloat64ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TO_FLOAT64_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestToFloat64ConstantTestVtable {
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

pub unsafe fn is_float32_int32(val: i32) -> bool { val >= -(1 << 23) && val <= 1 << 23 }

pub unsafe fn is_float32_uint32(val: u32) -> bool { val <= 1 << 23 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTestToFloat32ConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestToFloat32ConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestToFloat32ConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let range = ValueHelper::float32_vector();
        for at_1 in rt::each(range.begin(), range.end()) {
            let i = *at_1 as f64;
            let n = r.jsgraph().constant_no_hole(i);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_float32_constant(c, i as f32);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            if !is_float32_int32(i) {
                continue;
            }
            let n = r.jsgraph().constant_no_hole(i as f64);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_float32_constant(c, i as f32);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            if !is_float32_uint32(i) {
                continue;
            }
            let n = r.jsgraph().constant_no_hole(i as f64);
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_float32_constant(c, i as f32);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_float32_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToFloat32_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 330)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 330), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestToFloat32ConstantTest>(TestFactoryImpl::<RepresentationChangeTestToFloat32ConstantTest>::new_representation_change_test_to_float32_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestToFloat32ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TO_FLOAT32_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestToFloat32ConstantTestVtable {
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
pub struct RepresentationChangeTestToInt32ConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestToInt32ConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestToInt32ConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let value = i as f64;
            let n = r.jsgraph().constant_no_hole(value);
            NodeProperties::set_type(n, Type::constant(value, r.zone()));
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_int32_constant(c, i);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_int32_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToInt32_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 363)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 363), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 363), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestToInt32ConstantTest>(TestFactoryImpl::<RepresentationChangeTestToInt32ConstantTest>::new_representation_change_test_to_int32_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestToInt32ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TO_INT32_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestToInt32ConstantTestVtable {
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
pub struct RepresentationChangeTestToUint32ConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestToUint32ConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestToUint32ConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let value = i as f64;
            let n = r.jsgraph().constant_no_hole(value);
            NodeProperties::set_type(n, Type::constant(value, r.zone()));
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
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
            r.check_uint32_constant(c, i);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_uint32_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToUint32_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 379)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 379), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 379), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestToUint32ConstantTest>(TestFactoryImpl::<RepresentationChangeTestToUint32ConstantTest>::new_representation_change_test_to_uint32_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestToUint32ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TO_UINT32_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestToUint32ConstantTestVtable {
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
pub struct RepresentationChangeTestToInt64ConstantTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestToInt64ConstantTest, base: RepresentationChangeTest);

impl RepresentationChangeTestToInt64ConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let value = i as f64;
            let n = r.jsgraph().constant_no_hole(value);
            NodeProperties::set_type(n, Type::constant(value, r.zone()));
            let use_ = r.return_(n);
            let c = r.changer().get_representation_for(
                n,
                MachineRepresentation::Tagged,
                TypeCache::get().safe_integer,
                use_,
                UseInfo::new(
                    MachineRepresentation::Word64,
                    Truncation::none(),
                    TypeCheckKind::None,
                    FeedbackSource::new(),
                ),
            );
            r.check_int64_constant(c, i as isize);
        }
    }
}

pub static REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_to_int64_constant_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToInt64_constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 393)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 393), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 393), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestToInt64ConstantTest>(TestFactoryImpl::<RepresentationChangeTestToInt64ConstantTest>::new_representation_change_test_to_int64_constant_test())).0).release().cast())
    };
}

impl RepresentationChangeTestToInt64ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TO_INT64_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestToInt64ConstantTestVtable {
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
pub struct RepresentationChangeTestWord64Test {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestWord64Test, base: RepresentationChangeTest);

impl RepresentationChangeTestWord64Test {
    pub unsafe fn test_body(&self) {
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word8,
            TypeCache::get().int8,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word8,
            TypeCache::get().uint8,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word16,
            TypeCache::get().int16,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word16,
            TypeCache::get().uint16,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt32ToInt64,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation_with_use_info(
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
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeUint32ToUint64,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation_with_use_info(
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
        self.check_change_machine_representation(
            IrOpcodeValue::TruncateInt64ToInt32,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::TruncateInt64ToInt32,
            MachineRepresentation::Word64,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::TruncateInt64ToInt32,
            MachineRepresentation::Word64,
            TypeCache::get().safe_integer,
            MachineRepresentation::Word32,
            UseInfo::truncating_word32(),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedInt64ToInt32,
            MachineRepresentation::Word64,
            TypeCache::get().safe_integer,
            MachineRepresentation::Word32,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedUint64ToInt32,
            MachineRepresentation::Word64,
            TypeCache::get().positive_safe_integer,
            MachineRepresentation::Word32,
            UseInfo::checked_signed32_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().safe_integer,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_int64,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_int64,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::new(
                MachineRepresentation::Word64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::ArrayIndex,
                FeedbackSource::new(),
            ),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToUint64,
            MachineRepresentation::Float64,
            TypeCache::get().double_representable_uint64,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt64ToFloat64,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Float64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt64ToFloat64,
            MachineRepresentation::Word64,
            Type::unsigned32(),
            MachineRepresentation::Float64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt64ToFloat64,
            MachineRepresentation::Word64,
            TypeCache::get().safe_integer,
            MachineRepresentation::Float64,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float32,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float32,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt64,
            MachineRepresentation::Float32,
            TypeCache::get().double_representable_int64,
            MachineRepresentation::Word64,
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float32,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float32,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Float32,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::new(
                MachineRepresentation::Word64,
                Truncation::any(IdentifyZeros::IdentifyZeros, false),
                TypeCheckKind::ArrayIndex,
                FeedbackSource::new(),
            ),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float32,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToUint64,
            MachineRepresentation::Float32,
            TypeCache::get().double_representable_uint64,
            MachineRepresentation::Word64,
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::CheckedFloat64ToInt64,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeInt64ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Float32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            Type::signed32(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            Type::unsigned32(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            TypeCache::get().safe_integer,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            TypeCache::get().double_representable_int64,
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::ChangeTaggedToInt64,
            MachineRepresentation::Tagged,
            TypeCache::get().double_representable_int64,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Tagged,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::TaggedPointer,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::word64(IdentifyZeros::IdentifyZeros),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::Tagged,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_two_changes_with_use_info(
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToInt64,
            MachineRepresentation::TaggedPointer,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedTaggedToInt64,
            MachineRepresentation::Tagged,
            TypeCache::get().double_representable_int64_or_minus_zero,
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedSignedToInt64,
            MachineRepresentation::TaggedSigned,
            Type::signed_small(),
            MachineRepresentation::Word64,
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedTaggedToInt64,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedTaggedToInt64,
            MachineRepresentation::TaggedPointer,
            Type::number(),
            MachineRepresentation::Word64,
            UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
        self.check_two_changes(
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Word64,
            Type::signed31(),
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeInt32ToTagged,
            MachineRepresentation::Word64,
            Type::signed32(),
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeUint32ToTagged,
            MachineRepresentation::Word64,
            Type::unsigned32(),
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt64ToTagged,
            MachineRepresentation::Word64,
            TypeCache::get().safe_integer,
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeUint64ToTagged,
            MachineRepresentation::Word64,
            TypeCache::get().positive_safe_integer,
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::TruncateInt64ToInt32,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Word64,
            Type::signed31(),
            MachineRepresentation::TaggedSigned,
        );
        if smi_values_are32_bits() {
            self.check_two_changes(
                IrOpcodeValue::TruncateInt64ToInt32,
                IrOpcodeValue::ChangeInt32ToTagged,
                MachineRepresentation::Word64,
                Type::signed32(),
                MachineRepresentation::TaggedSigned,
            );
        }
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedInt64ToTaggedSigned,
            MachineRepresentation::Word64,
            TypeCache::get().safe_integer,
            MachineRepresentation::TaggedSigned,
            UseInfo::checked_signed_small_as_tagged_signed(FeedbackSource::new(), IdentifyZeros::DistinguishZeros),
        );
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedUint64ToTaggedSigned,
            MachineRepresentation::Word64,
            TypeCache::get().positive_safe_integer,
            MachineRepresentation::TaggedSigned,
            UseInfo::checked_signed_small_as_tagged_signed(FeedbackSource::new(), IdentifyZeros::DistinguishZeros),
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeInt64ToFloat64,
            IrOpcodeValue::ChangeFloat64ToTaggedPointer,
            MachineRepresentation::Word64,
            TypeCache::get().safe_integer,
            MachineRepresentation::TaggedPointer,
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_WORD64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_word64_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_WORD64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Word64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/representation-change-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    407,
                ))
                .0,
            ),
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".p(),
                407,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".p(),
                407,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestWord64Test>(
                    TestFactoryImpl::<RepresentationChangeTestWord64Test>::new_representation_change_test_word64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RepresentationChangeTestWord64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_WORD64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestWord64TestVtable {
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
pub struct RepresentationChangeTestSingleChangesTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestSingleChangesTest, base: RepresentationChangeTest);

impl RepresentationChangeTestSingleChangesTest {
    pub unsafe fn test_body(&self) {
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToBit,
            MachineRepresentation::Tagged,
            Type::boolean(),
            MachineRepresentation::Bit,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeBitToTagged,
            MachineRepresentation::Bit,
            Type::boolean(),
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Word32,
            Type::signed31(),
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt32ToTagged,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeUint32ToTagged,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToTagged,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat64ToInt32,
            IrOpcodeValue::ChangeInt31ToTaggedSigned,
            MachineRepresentation::Float64,
            Type::signed31(),
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat64ToInt32,
            IrOpcodeValue::ChangeInt32ToTagged,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat64ToUint32,
            IrOpcodeValue::ChangeUint32ToTagged,
            MachineRepresentation::Float64,
            Type::unsigned32(),
            MachineRepresentation::Tagged,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToInt32,
            MachineRepresentation::Tagged,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToUint32,
            MachineRepresentation::Tagged,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToFloat64,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Float64,
        );
        self.check_change(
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
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToFloat64,
            MachineRepresentation::Tagged,
            Type::signed31(),
            MachineRepresentation::Float64,
        );
        // Int32,Uint32 <-> Float64 are actually machine conversions.
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt32ToFloat64,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float64,
        );
        self.check_change_machine_representation_with_use_info(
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
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeUint32ToFloat64,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Float64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToInt32,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToUint32,
            MachineRepresentation::Float64,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Float64,
            Type::number(),
            MachineRepresentation::Float32,
        );
        // Int32,Uint32 <-> Float32 require two changes.
        self.check_two_changes(
            IrOpcodeValue::ChangeInt32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float32,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeUint32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            MachineRepresentation::Float32,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToInt32,
            MachineRepresentation::Float32,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToUint32,
            MachineRepresentation::Float32,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        // Float32 <-> Tagged require two changes.
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::ChangeFloat64ToTagged,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Tagged,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeTaggedToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Tagged,
            Type::number(),
            MachineRepresentation::Float32,
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_single_changes_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleChanges".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 644)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 644), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 644), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestSingleChangesTest>(TestFactoryImpl::<RepresentationChangeTestSingleChangesTest>::new_representation_change_test_single_changes_test())).0).release().cast())
    };
}

impl RepresentationChangeTestSingleChangesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_SINGLE_CHANGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestSingleChangesTestVtable {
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
pub struct RepresentationChangeTestSignednessInWord32Test {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestSignednessInWord32Test, base: RepresentationChangeTest);

impl RepresentationChangeTestSignednessInWord32Test {
    pub unsafe fn test_body(&self) {
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToInt32,
            MachineRepresentation::Tagged,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeTaggedToUint32,
            MachineRepresentation::Tagged,
            Type::unsigned32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeInt32ToFloat64,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float64,
        );
        self.check_change_machine_representation(
            IrOpcodeValue::ChangeFloat64ToInt32,
            MachineRepresentation::Float64,
            Type::signed32(),
            MachineRepresentation::Word32,
        );
        self.check_change_machine_representation_with_use_info(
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
        self.check_change_machine_representation_with_use_info(
            IrOpcodeValue::CheckedTruncateTaggedToWord32,
            MachineRepresentation::Tagged,
            Type::non_internal(),
            MachineRepresentation::Word32,
            UseInfo::checked_number_or_oddball_as_word32(FeedbackSource::new()),
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeInt32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToFloat32,
            MachineRepresentation::Word32,
            Type::signed32(),
            MachineRepresentation::Float32,
        );
        self.check_two_changes(
            IrOpcodeValue::ChangeFloat32ToFloat64,
            IrOpcodeValue::TruncateFloat64ToWord32,
            MachineRepresentation::Float32,
            Type::number(),
            MachineRepresentation::Word32,
        );
        self.check_change(
            IrOpcodeValue::CheckedUint32ToInt32,
            MachineRepresentation::Word32,
            Type::unsigned32(),
            UseInfo::checked_signed32_as_word32(IdentifyZeros::IdentifyZeros, FeedbackSource::new()),
        );
    }
}

pub static REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_signedness_in_word32_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"SignednessInWord32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 732)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 732), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 732), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestSignednessInWord32Test>(TestFactoryImpl::<RepresentationChangeTestSignednessInWord32Test>::new_representation_change_test_signedness_in_word32_test())).0).release().cast())
    };
}

impl RepresentationChangeTestSignednessInWord32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_SIGNEDNESS_IN_WORD32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestSignednessInWord32TestVtable {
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
pub struct RepresentationChangeTestMinusZeroCheckTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestMinusZeroCheckTest, base: RepresentationChangeTest);

impl RepresentationChangeTestMinusZeroCheckTest {
    pub unsafe fn test_body(&self) {
        self.test_minus_zero_check(IrOpcodeValue::CheckedFloat64ToInt32, Type::number_or_oddball());
        // plain_number cannot be minus zero so the minus zero check should be
        // eliminated.
        self.test_minus_zero_check(IrOpcodeValue::CheckedFloat64ToInt32, Type::plain_number());
    }
}

pub static REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_minus_zero_check_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MinusZeroCheck".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 765)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 765), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 765), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestMinusZeroCheckTest>(TestFactoryImpl::<RepresentationChangeTestMinusZeroCheckTest>::new_representation_change_test_minus_zero_check_test())).0).release().cast())
    };
}

impl RepresentationChangeTestMinusZeroCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_MINUS_ZERO_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestMinusZeroCheckTestVtable {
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
pub struct RepresentationChangeTestNopsTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestNopsTest, base: RepresentationChangeTest);

impl RepresentationChangeTestNopsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        // X -> X is always a nop for any single representation X.
        let mut i: usize = 0;
        while i < rt::len(MACHINE_TYPES.p()) {
            r.check_nop(
                MACHINE_TYPES.p().cast::<MachineType>().add(i).representation(),
                Type::number(),
                MACHINE_TYPES.p().cast::<MachineType>().add(i).representation(),
            );
            i += 1;
        }
        // 32-bit floats.
        r.check_nop(MachineRepresentation::Float32, Type::number(), MachineRepresentation::Float32);
        // 32-bit words can be used as smaller word sizes and vice versa, because
        // loads from memory implicitly sign or zero extend the value to the
        // full machine word size, and stores implicitly truncate.
        r.check_nop(MachineRepresentation::Word32, Type::signed32(), MachineRepresentation::Word8);
        r.check_nop(MachineRepresentation::Word32, Type::signed32(), MachineRepresentation::Word16);
        r.check_nop(MachineRepresentation::Word32, Type::signed32(), MachineRepresentation::Word32);
        r.check_nop(MachineRepresentation::Word8, Type::signed32(), MachineRepresentation::Word32);
        r.check_nop(MachineRepresentation::Word16, Type::signed32(), MachineRepresentation::Word32);
        // kRepBit (result of comparison) is implicitly a wordish thing.
        r.check_nop(MachineRepresentation::Bit, Type::boolean(), MachineRepresentation::Word8);
        r.check_nop(MachineRepresentation::Bit, Type::boolean(), MachineRepresentation::Word16);
        r.check_nop(MachineRepresentation::Bit, Type::boolean(), MachineRepresentation::Word32);
    }
}

pub static REPRESENTATION_CHANGE_TEST_NOPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_nops_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_NOPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Nops".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/representation-change-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    772,
                ))
                .0,
            ),
            get_type_id_representation_change_test(),
            SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".p(),
                772,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/representation-change-unittest.cc".p(),
                772,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestNopsTest>(
                    TestFactoryImpl::<RepresentationChangeTestNopsTest>::new_representation_change_test_nops_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RepresentationChangeTestNopsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_NOPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestNopsTestVtable {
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
pub struct RepresentationChangeTestTypeErrorsTest {
    pub base: RepresentationChangeTest,
}

rt::derives!(RepresentationChangeTestTypeErrorsTest, base: RepresentationChangeTest);

impl RepresentationChangeTestTypeErrorsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = RepresentationChangerTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        // Floats cannot be implicitly converted to/from comparison conditions.
        r.check_type_error(MachineRepresentation::Bit, Type::number(), MachineRepresentation::Float32);
        r.check_type_error(MachineRepresentation::Bit, Type::boolean(), MachineRepresentation::Float32);
        // Word64 is internal and shouldn't be implicitly converted.
        r.check_type_error(MachineRepresentation::Word64, Type::internal(), MachineRepresentation::Tagged);
        r.check_type_error(MachineRepresentation::Tagged, Type::number(), MachineRepresentation::Word64);
        r.check_type_error(MachineRepresentation::Tagged, Type::boolean(), MachineRepresentation::Word64);
        r.check_type_error(MachineRepresentation::Word64, Type::internal(), MachineRepresentation::Word32);
        r.check_type_error(MachineRepresentation::Word32, Type::number(), MachineRepresentation::Word64);
    }
}

pub static REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_representation_change_test_type_errors_test_test_info() {
    *REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RepresentationChangeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeErrors".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 808)).0), get_type_id_representation_change_test(), SuiteApiResolver::<RepresentationChangeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 808), SuiteApiResolver::<RepresentationChangeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/representation-change-unittest.cc".p(), 808), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRepresentationChangeTestTypeErrorsTest>(TestFactoryImpl::<RepresentationChangeTestTypeErrorsTest>::new_representation_change_test_type_errors_test())).0).release().cast())
    };
}

impl RepresentationChangeTestTypeErrorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RepresentationChangeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REPRESENTATION_CHANGE_TEST_TYPE_ERRORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RepresentationChangeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RepresentationChangeTestTypeErrorsTestVtable {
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
