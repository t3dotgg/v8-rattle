// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/representation-change-unittest.cc

use crate::include::v8_internal::SmiValuesAre32Bits;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3efd_f3efd, __Cr_unique_ptr_7f46_e7f46, __Cr_unique_ptr_e5e0_6e5e0, make_unique_T_712,
    unique_ptr_3a54, unique_ptr_4d15, unique_ptr_549f, unique_ptr_6b67, unique_ptr_71cb, unique_ptr_88c1,
    unique_ptr_8f74, unique_ptr_bd1e, unique_ptr_df42, unique_ptr_f5de,
};
use crate::lib::string::string;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_2e9a3, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_a67a9,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{TruncateKind, truncate_kind};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{Float64Matcher, FloatMatcher, IntMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpEqualTo_f32, OpHash_f32, OpParameter, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5,
};
use crate::src::compiler::representation_change::RepresentationChanger;
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{CheckMinusZeroParameters, CheckMinusZeroParametersOf};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{Truncation, UseInfo, kDistinguishZeros, kIdentifyZeros, type_check_kind};
use crate::src::copies::base::logging::{CmpEQImpl_isize_isize, CmpNEImpl_Node_ptr_Node_ptr};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::test_::common::value_helper::{FloatCompareWrapper, ValueHelper};
use crate::test_::unittests::compiler::graph_and_builders::GraphAndBuilders;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_90ae, CmpEQImpl_e87b};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RepresentationChangeTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangerTester {
    pub base_GraphAndBuilders: GraphAndBuilders,
    pub base_JSHeapBrokerTestBase: JSHeapBrokerTestBase,
    pub isolate_: *mut Isolate,
    pub javascript_: JSOperatorBuilder,
    pub jsgraph_: JSGraph,
    pub changer_: RepresentationChanger,
}

impl rt::Destroy for RepresentationChangerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepresentationChangerTester) { RepresentationChangerTester::dtor(this) }
}

impl RepresentationChangerTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSGraph::dtor(&raw mut (*this).jsgraph_);
        JSHeapBrokerTestBase::dtor(&raw mut (*this).base_JSHeapBrokerTestBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, num_parameters: i32) {
        GraphAndBuilders::ctor(this as *mut GraphAndBuilders, zone);
        JSHeapBrokerTestBase::ctor(&raw mut (*this).base_JSHeapBrokerTestBase, isolate, zone);
        (*this).isolate_ = isolate;
        JSOperatorBuilder::ctor(&raw mut (*this).javascript_, zone);
        JSGraph::ctor(
            &raw mut (*this).jsgraph_,
            isolate,
            (*this).base_GraphAndBuilders.main_graph_,
            &raw mut (*this).base_GraphAndBuilders.main_common_,
            &raw mut (*this).javascript_,
            &raw mut (*this).base_GraphAndBuilders.main_simplified_,
            &raw mut (*this).base_GraphAndBuilders.main_machine_,
        );
        RepresentationChanger::ctor(
            &raw mut (*this).changer_,
            &raw mut (*this).jsgraph_,
            JSHeapBrokerTestBase::broker(&raw mut (*this).base_JSHeapBrokerTestBase),
            std::ptr::null_mut::<SimplifiedLoweringVerifier>(),
        );
        let s = TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Start(Self::common(this), num_parameters));
        TFGraph::SetStart(Self::graph(this), s);
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { (*this).base_GraphAndBuilders.main_graph_ }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        &raw mut (*this).base_GraphAndBuilders.main_common_
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph_ }

    #[inline]
    pub unsafe fn changer(this: *mut Self) -> *mut RepresentationChanger { &raw mut (*this).changer_ }

    /// TODO(titzer): use ValueChecker / ValueUtil
    #[inline]
    pub unsafe fn CheckInt32Constant(this: *mut Self, n: *mut Node, expected: i32) {
        let m = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(n);
        rt::check!(m.base.compiler_HasResolvedValue_const_a8ed3(), V8_Fatal, c"m.HasResolvedValue()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected,
            *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == m.ResolvedValue()");
    }

    #[inline]
    pub unsafe fn CheckInt64Constant(this: *mut Self, n: *mut Node, expected: isize) {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(n);
        rt::check!(
            ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base),
            V8_Fatal,
            c"m.HasResolvedValue()"
        );
        let _cmp = CmpEQImpl_isize_isize(
            expected,
            *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == m.ResolvedValue()");
    }

    #[inline]
    pub unsafe fn CheckUint32Constant(this: *mut Self, n: *mut Node, expected: u32) {
        let m = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc(n);
        rt::check!(m.base.compiler_HasResolvedValue_const_a8ed3(), V8_Fatal, c"m.HasResolvedValue()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected as i32,
            *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base) as i32,
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(expected) == static_cast<int>(m.ResolvedValue())");
    }

    #[inline]
    pub unsafe fn CheckFloat64Constant(this: *mut Self, n: *mut Node, expected: f64) {
        let m = Float64Matcher::new(n);
        rt::check!(
            ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base),
            V8_Fatal,
            c"m.HasResolvedValue()"
        );
        let _cmp = CmpEQImpl_e87b(
            FloatCompareWrapper::<f64>::new(expected),
            FloatCompareWrapper::<f64>::new(Float64Matcher::ScalarValue(&raw const m)),
        );
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(m.ScalarValue())");
    }

    #[inline]
    pub unsafe fn CheckFloat32Constant(this: *mut Self, n: *mut Node, expected: f32) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kFloat32Constant, Node::opcode(n));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kFloat32Constant == n->opcode()");
        let fval = *OpParameter::<f32, OpEqualTo_f32, OpHash_f32>(Node::op(n));
        let _cmp = CmpEQImpl_90ae(FloatCompareWrapper::<f32>::new(expected), FloatCompareWrapper::<f32>::new(fval));
        rt::check!(_cmp, V8_Fatal, c"FloatWrapper(expected) == FloatWrapper(fval)");
    }

    #[inline]
    pub unsafe fn CheckNumberConstant(this: *mut Self, n: *mut Node, expected: f64) {
        let m = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(n);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kNumberConstant, Node::opcode(n));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == n->opcode()");
        rt::check!(
            ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const m.base),
            V8_Fatal,
            c"m.HasResolvedValue()"
        );
        let _cmp = CmpEQImpl_e87b(
            FloatCompareWrapper::<f64>::new(expected),
            FloatCompareWrapper::<f64>::new(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(
                &raw const m.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(m.ResolvedValue())");
    }

    #[inline]
    pub unsafe fn Parameter(this: *mut Self, index: i32) -> *mut Node {
        let n = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::Parameter(Self::common(this), index, std::ptr::null::<i8>()),
            TFGraph::start(Self::graph(this)),
        );
        NodeProperties::SetType(n, Type::Any());
        n
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, input: *mut Node) -> *mut Node {
        let n = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            CommonOperatorBuilder::Return(Self::common(this), 1),
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
            input,
            TFGraph::start(Self::graph(this)),
            TFGraph::start(Self::graph(this)),
        );
        n
    }

    #[inline]
    pub unsafe fn CheckTypeError(
        this: *mut Self,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        (*Self::changer(this)).testing_type_errors_ = true;
        (*Self::changer(this)).type_error_ = false;
        let n = Self::Parameter(this, 0);
        let use_ = Self::Return(this, n);
        let c = RepresentationChanger::GetRepresentationFor(
            Self::changer(this),
            n,
            from,
            from_type,
            use_,
            UseInfo::new(to, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new()),
        );
        rt::check!((*Self::changer(this)).type_error_, V8_Fatal, c"changer()->type_error_");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, c);
        rt::check!(_cmp, V8_Fatal, c"n == c");
    }

    #[inline]
    pub unsafe fn CheckNop(this: *mut Self, from: MachineRepresentation, from_type: Type, to: MachineRepresentation) {
        let n = Self::Parameter(this, 0);
        let use_ = Self::Return(this, n);
        let c = RepresentationChanger::GetRepresentationFor(
            Self::changer(this),
            n,
            from,
            from_type,
            use_,
            UseInfo::new(to, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new()),
        );
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, c);
        rt::check!(_cmp, V8_Fatal, c"n == c");
    }
}

pub static kMachineTypes: rt::Const<[MachineType; 11]> = rt::Const::new([
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 },
    MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest),
    pub delete: unsafe fn(*mut RepresentationChangeTest),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest),
    pub Setup: unsafe fn(*mut RepresentationChangeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_VTABLE: rt::Const<(rt::VTable<RepresentationChangeTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RepresentationChangeTest_vtable {
            destroy: RepresentationChangeTest::dtor,
            delete: |p0| unsafe {
                RepresentationChangeTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RepresentationChangeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const RepresentationChangeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

    #[inline]
    pub unsafe fn CheckChange(
        this: *mut Self,
        expected: IrOpcode_Value,
        from: MachineRepresentation,
        from_type: Type,
        use_info: UseInfo,
    ) {
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        rt::local!(local_zone, Zone);
        Zone::ctor(
            local_zone,
            Isolate::allocator(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            c"CheckChange".as_ptr(),
        );
        let _local_zone = rt::guard(local_zone);
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            local_zone,
            0,
        );
        let _r = rt::guard(r);
        let n = RepresentationChangerTester::Parameter(r, 0);
        let use_ = RepresentationChangerTester::Return(r, n);
        let c = RepresentationChanger::GetRepresentationFor(
            RepresentationChangerTester::changer(r),
            n,
            from,
            from_type,
            use_,
            use_info,
        );
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(c, n);
        rt::check!(_cmp, V8_Fatal, c"c != n");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, Node::opcode(c));
        rt::check!(_cmp, V8_Fatal, c"expected == c->opcode()");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, Node::InputAt(c, 0));
        rt::check!(_cmp, V8_Fatal, c"n == c->InputAt(0)");
        if expected == IrOpcode::kCheckedFloat64ToInt32
            || expected == IrOpcode::kCheckedFloat64ToInt64
            || expected == IrOpcode::kCheckedTaggedToInt64
        {
            let mode: CheckForMinusZeroMode = if Type::Maybe(&raw const from_type, Type::MinusZero()) {
                UseInfo::minus_zero_check(&raw const use_info)
            } else {
                check_for_minus_zero_mode::kDontCheckForMinusZero
            };
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
                mode,
                CheckMinusZeroParameters::mode(CheckMinusZeroParametersOf(Node::op(c))),
            );
            rt::check!(_cmp, V8_Fatal, c"mode == CheckMinusZeroParametersOf(c->op()).mode()");
        } else if expected == IrOpcode::kTruncateFloat64ToInt64 {
            rt::check!(
                truncate_kind::kArchitectureDefault
                    == *OpParameter::<TruncateKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(
                        Node::op(c)
                    ),
                V8_Fatal,
                c"TruncateKind::kArchitectureDefault == OpParameter<TruncateKind>(c->op())"
            );
        }
    }

    #[inline]
    pub unsafe fn representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(
        this: *mut Self,
        expected: IrOpcode_Value,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        Self::CheckChange(
            this,
            expected,
            from,
            from_type,
            UseInfo::new(to, Truncation::Any(kDistinguishZeros, false), type_check_kind::kNone, FeedbackSource::new()),
        );
    }

    #[inline]
    pub unsafe fn CheckTwoChanges_UseInfo(
        this: *mut Self,
        expected2: IrOpcode_Value,
        expected1: IrOpcode_Value,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
        use_info: UseInfo,
    ) {
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        rt::local!(local_zone, Zone);
        Zone::ctor(
            local_zone,
            Isolate::allocator(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            c"CheckTwoChanges".as_ptr(),
        );
        let _local_zone = rt::guard(local_zone);
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            local_zone,
            0,
        );
        let _r = rt::guard(r);
        let n = RepresentationChangerTester::Parameter(r, 0);
        let use_ = RepresentationChangerTester::Return(r, n);
        let c1 = RepresentationChanger::GetRepresentationFor(
            RepresentationChangerTester::changer(r),
            n,
            from,
            from_type,
            use_,
            use_info,
        );
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(c1, n);
        rt::check!(_cmp, V8_Fatal, c"c1 != n");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected1, Node::opcode(c1));
        rt::check!(_cmp, V8_Fatal, c"expected1 == c1->opcode()");
        if expected1 == IrOpcode::kCheckedFloat64ToInt32 || expected1 == IrOpcode::kCheckedFloat64ToInt64 {
            let mode: CheckForMinusZeroMode = if Type::Maybe(&raw const from_type, Type::MinusZero()) {
                UseInfo::minus_zero_check(&raw const use_info)
            } else {
                check_for_minus_zero_mode::kDontCheckForMinusZero
            };
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
                mode,
                CheckMinusZeroParameters::mode(CheckMinusZeroParametersOf(Node::op(c1))),
            );
            rt::check!(_cmp, V8_Fatal, c"mode == CheckMinusZeroParametersOf(c1->op()).mode()");
        } else if expected1 == IrOpcode::kTruncateFloat64ToInt64 {
            rt::check!(
                truncate_kind::kArchitectureDefault
                    == *OpParameter::<TruncateKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(
                        Node::op(c1)
                    ),
                V8_Fatal,
                c"TruncateKind::kArchitectureDefault == OpParameter<TruncateKind>(c1->op())"
            );
        }
        let c2 = Node::InputAt(c1, 0);
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(c2, n);
        rt::check!(_cmp, V8_Fatal, c"c2 != n");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected2, Node::opcode(c2));
        rt::check!(_cmp, V8_Fatal, c"expected2 == c2->opcode()");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(n, Node::InputAt(c2, 0));
        rt::check!(_cmp, V8_Fatal, c"n == c2->InputAt(0)");
    }

    #[inline]
    pub unsafe fn CheckTwoChanges(
        this: *mut Self,
        expected2: IrOpcode_Value,
        expected1: IrOpcode_Value,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
    ) {
        Self::CheckTwoChanges_UseInfo(
            this,
            expected2,
            expected1,
            from,
            from_type,
            to,
            UseInfo::new(to, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new()),
        );
    }

    #[inline]
    pub unsafe fn representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(
        this: *mut Self,
        expected: IrOpcode_Value,
        from: MachineRepresentation,
        from_type: Type,
        to: MachineRepresentation,
        use_info: UseInfo,
    ) {
        Self::CheckChange(this, expected, from, from_type, use_info);
    }

    #[inline]
    pub unsafe fn TestMinusZeroCheck(this: *mut Self, expected: IrOpcode_Value, from_type: Type) {
        Self::CheckChange(
            this,
            expected,
            machine_representation::kFloat64,
            from_type,
            UseInfo::CheckedSignedSmallAsWord32(kDistinguishZeros, FeedbackSource::new()),
        );
        Self::CheckChange(
            this,
            expected,
            machine_representation::kFloat64,
            from_type,
            UseInfo::CheckedSignedSmallAsWord32(kIdentifyZeros, FeedbackSource::new()),
        );
        Self::CheckChange(
            this,
            expected,
            machine_representation::kFloat64,
            from_type,
            UseInfo::CheckedSigned32AsWord32(kDistinguishZeros, FeedbackSource::new()),
        );
        Self::CheckChange(
            this,
            expected,
            machine_representation::kFloat64,
            from_type,
            UseInfo::CheckedSigned32AsWord32(kDistinguishZeros, FeedbackSource::new()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_BoolToBit_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_BoolToBit_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_BoolToBit_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_BoolToBit_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_BoolToBit_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_BoolToBit_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_BoolToBit_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_BoolToBit_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_BoolToBit_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_BoolToBit_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_BoolToBit_constant_Test_vtable {
        destroy: RepresentationChangeTest_BoolToBit_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_BoolToBit_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_BoolToBit_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_BoolToBit_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_BoolToBit_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let true_node = JSGraph::TrueConstant(RepresentationChangerTester::jsgraph(r)).to_Node_ptr();
        let true_use = RepresentationChangerTester::Return(r, true_node);
        let true_bit = RepresentationChanger::GetRepresentationFor(
            RepresentationChangerTester::changer(r),
            true_node,
            machine_representation::kTagged,
            Type::None_(),
            true_use,
            UseInfo::new(
                machine_representation::kBit,
                Truncation::None_(),
                type_check_kind::kNone,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangerTester::CheckInt32Constant(r, true_bit, 1);
        let false_node = JSGraph::FalseConstant(RepresentationChangerTester::jsgraph(r)).to_Node_ptr();
        let false_use = RepresentationChangerTester::Return(r, false_node);
        let false_bit = RepresentationChanger::GetRepresentationFor(
            RepresentationChangerTester::changer(r),
            false_node,
            machine_representation::kTagged,
            Type::None_(),
            false_use,
            UseInfo::new(
                machine_representation::kBit,
                Truncation::None_(),
                type_check_kind::kNone,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangerTester::CheckInt32Constant(r, false_bit, 0);
    }
}

pub static RepresentationChangeTest_BoolToBit_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_BoolToBit_constant_Test_test_info_() {
    *RepresentationChangeTest_BoolToBit_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a54);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BoolToBit_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_3a54::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_BoolToBit_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_BoolToBit_constant_Test>::internal_new_24bed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_BoolToBit_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToTagged_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToTagged_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_ToTagged_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_ToTagged_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_ToTagged_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_ToTagged_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_ToTagged_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_ToTagged_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_ToTagged_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_ToTagged_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_ToTagged_constant_Test_vtable {
        destroy: RepresentationChangeTest_ToTagged_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_ToTagged_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_ToTagged_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_ToTagged_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_ToTagged_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let range_1 = ValueHelper::float64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kFloat64,
                Type::None_(),
                use_,
                UseInfo::new(
                    machine_representation::kTagged,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckNumberConstant(r, c, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kWord32,
                Type::Signed32(),
                use_,
                UseInfo::new(
                    machine_representation::kTagged,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckNumberConstant(r, c, i as f64);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kWord32,
                Type::Unsigned32(),
                use_,
                UseInfo::new(
                    machine_representation::kTagged,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckNumberConstant(r, c, i as f64);
        }
    }
}

pub static RepresentationChangeTest_ToTagged_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_ToTagged_constant_Test_test_info_() {
    *RepresentationChangeTest_ToTagged_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b67);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToTagged_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_6b67::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_ToTagged_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_ToTagged_constant_Test>::internal_new_4f317(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_ToTagged_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToFloat64_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToFloat64_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_ToFloat64_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_ToFloat64_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_ToFloat64_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_ToFloat64_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_ToFloat64_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_ToFloat64_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_ToFloat64_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_ToFloat64_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_ToFloat64_constant_Test_vtable {
        destroy: RepresentationChangeTest_ToFloat64_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_ToFloat64_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_ToFloat64_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_ToFloat64_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_ToFloat64_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let range_1 = ValueHelper::float64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kTagged,
                Type::None_(),
                use_,
                UseInfo::new(
                    machine_representation::kFloat64,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckFloat64Constant(r, c, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kWord32,
                Type::Signed32(),
                use_,
                UseInfo::new(
                    machine_representation::kFloat64,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckFloat64Constant(r, c, i as f64);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kWord32,
                Type::Unsigned32(),
                use_,
                UseInfo::new(
                    machine_representation::kFloat64,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckFloat64Constant(r, c, i as f64);
        }
        let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), 0.0);
        let use_ = RepresentationChangerTester::Return(r, n);
        let c = RepresentationChanger::GetRepresentationFor(
            RepresentationChangerTester::changer(r),
            n,
            machine_representation::kWord64,
            Type::Range_f64(0.0, 0.0, GraphAndBuilders::zone(r as *const GraphAndBuilders)),
            use_,
            UseInfo::new(
                machine_representation::kFloat64,
                Truncation::None_(),
                type_check_kind::kNone,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangerTester::CheckFloat64Constant(r, c, 0.0);
    }
}

pub static RepresentationChangeTest_ToFloat64_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_ToFloat64_constant_Test_test_info_() {
    *RepresentationChangeTest_ToFloat64_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_88c1);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToFloat64_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_88c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_ToFloat64_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_ToFloat64_constant_Test>::internal_new_99b9d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_ToFloat64_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

pub unsafe fn IsFloat32Int32(val: i32) -> bool { val >= -(1 << 23) && val <= 1 << 23 }

pub unsafe fn IsFloat32Uint32(val: u32) -> bool { val <= 1 << 23 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToFloat32_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToFloat32_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_ToFloat32_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_ToFloat32_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_ToFloat32_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_ToFloat32_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_ToFloat32_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_ToFloat32_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_ToFloat32_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_ToFloat32_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_ToFloat32_constant_Test_vtable {
        destroy: RepresentationChangeTest_ToFloat32_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_ToFloat32_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_ToFloat32_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_ToFloat32_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_ToFloat32_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let range_1 = ValueHelper::float32_vector();
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let i = *at_1 as f64;
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kTagged,
                Type::None_(),
                use_,
                UseInfo::new(
                    machine_representation::kFloat32,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckFloat32Constant(r, c, i as f32);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            if !IsFloat32Int32(i) {
                continue;
            }
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kWord32,
                Type::Signed32(),
                use_,
                UseInfo::new(
                    machine_representation::kFloat32,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckFloat32Constant(r, c, i as f32);
        }
        let range_3 = ValueHelper::uint32_vector();
        for i in rt::values(range_3.begin(), range_3.end()) {
            if !IsFloat32Uint32(i) {
                continue;
            }
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), i as f64);
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kWord32,
                Type::Unsigned32(),
                use_,
                UseInfo::new(
                    machine_representation::kFloat32,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckFloat32Constant(r, c, i as f32);
        }
    }
}

pub static RepresentationChangeTest_ToFloat32_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_ToFloat32_constant_Test_test_info_() {
    *RepresentationChangeTest_ToFloat32_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e5e0_6e5e0);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToFloat32_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                330,
            ),
            __Cr_unique_ptr_e5e0_6e5e0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_ToFloat32_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_ToFloat32_constant_Test>::internal_new_edf07(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_ToFloat32_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToInt32_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToInt32_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_ToInt32_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_ToInt32_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_ToInt32_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_ToInt32_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_ToInt32_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_ToInt32_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_ToInt32_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_ToInt32_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_ToInt32_constant_Test_vtable {
        destroy: RepresentationChangeTest_ToInt32_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_ToInt32_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_ToInt32_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_ToInt32_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_ToInt32_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let value = i as f64;
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), value);
            NodeProperties::SetType(n, Type::Constant(value, GraphAndBuilders::zone(r as *const GraphAndBuilders)));
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kTagged,
                Type::Signed32(),
                use_,
                UseInfo::new(
                    machine_representation::kWord32,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckInt32Constant(r, c, i);
        }
    }
}

pub static RepresentationChangeTest_ToInt32_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_ToInt32_constant_Test_test_info_() {
    *RepresentationChangeTest_ToInt32_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_71cb);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToInt32_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                363,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                363,
            ),
            unique_ptr_71cb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_ToInt32_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_ToInt32_constant_Test>::internal_new_c0b7a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_ToInt32_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToUint32_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToUint32_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_ToUint32_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_ToUint32_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_ToUint32_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_ToUint32_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_ToUint32_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_ToUint32_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_ToUint32_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_ToUint32_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_ToUint32_constant_Test_vtable {
        destroy: RepresentationChangeTest_ToUint32_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_ToUint32_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_ToUint32_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_ToUint32_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_ToUint32_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let range_1 = ValueHelper::uint32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let value = i as f64;
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), value);
            NodeProperties::SetType(n, Type::Constant(value, GraphAndBuilders::zone(r as *const GraphAndBuilders)));
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kTagged,
                Type::Unsigned32(),
                use_,
                UseInfo::new(
                    machine_representation::kWord32,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckUint32Constant(r, c, i);
        }
    }
}

pub static RepresentationChangeTest_ToUint32_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_ToUint32_constant_Test_test_info_() {
    *RepresentationChangeTest_ToUint32_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d15);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToUint32_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                379,
            ),
            unique_ptr_4d15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_ToUint32_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_ToUint32_constant_Test>::internal_new_75768(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_ToUint32_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToInt64_constant_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_ToInt64_constant_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_ToInt64_constant_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_ToInt64_constant_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_ToInt64_constant_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_ToInt64_constant_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_ToInt64_constant_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_ToInt64_constant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_ToInt64_constant_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_ToInt64_constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_ToInt64_constant_Test_vtable {
        destroy: RepresentationChangeTest_ToInt64_constant_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_ToInt64_constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_ToInt64_constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_ToInt64_constant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_ToInt64_constant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let value = i as f64;
            let n = JSGraph::ConstantNoHole(RepresentationChangerTester::jsgraph(r), value);
            NodeProperties::SetType(n, Type::Constant(value, GraphAndBuilders::zone(r as *const GraphAndBuilders)));
            let use_ = RepresentationChangerTester::Return(r, n);
            let c = RepresentationChanger::GetRepresentationFor(
                RepresentationChangerTester::changer(r),
                n,
                machine_representation::kTagged,
                (*TypeCache::Get()).kSafeInteger,
                use_,
                UseInfo::new(
                    machine_representation::kWord64,
                    Truncation::None_(),
                    type_check_kind::kNone,
                    FeedbackSource::new(),
                ),
            );
            RepresentationChangerTester::CheckInt64Constant(r, c, i as isize);
        }
    }
}

pub static RepresentationChangeTest_ToInt64_constant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_ToInt64_constant_Test_test_info_() {
    *RepresentationChangeTest_ToInt64_constant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f74);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToInt64_constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                393,
            ),
            unique_ptr_8f74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_ToInt64_constant_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_ToInt64_constant_Test>::internal_new_fb217(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_ToInt64_constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_Word64_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_Word64_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_Word64_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_Word64_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_Word64_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_Word64_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_Word64_Test),
    pub Setup: unsafe fn(*mut RepresentationChangeTest_Word64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_Word64_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_Word64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_Word64_Test_vtable {
        destroy: RepresentationChangeTest_Word64_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_Word64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_Word64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_Word64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_Word64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToInt64, machine_representation::kWord8, (*TypeCache::Get()).kInt8, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint32ToUint64, machine_representation::kWord8, (*TypeCache::Get()).kUint8, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToInt64, machine_representation::kWord16, (*TypeCache::Get()).kInt16, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint32ToUint64, machine_representation::kWord16, (*TypeCache::Get()).kUint16, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToInt64, machine_representation::kWord32, Type::Signed32(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToInt64, machine_representation::kWord32, Type::Signed32OrMinusZero(), machine_representation::kWord64, UseInfo::new(machine_representation::kWord64, Truncation::Any(kIdentifyZeros, false), type_check_kind::kNone, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint32ToUint64, machine_representation::kWord32, Type::Unsigned32(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint32ToUint64, machine_representation::kWord32, Type::Unsigned32OrMinusZero(), machine_representation::kWord64, UseInfo::new(machine_representation::kWord64, Truncation::Any(kIdentifyZeros, false), type_check_kind::kNone, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kTruncateInt64ToInt32, machine_representation::kWord64, Type::Signed32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kTruncateInt64ToInt32, machine_representation::kWord64, Type::Unsigned32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kTruncateInt64ToInt32, machine_representation::kWord64, (*TypeCache::Get()).kSafeInteger, machine_representation::kWord32, UseInfo::TruncatingWord32());
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedInt64ToInt32, machine_representation::kWord64, (*TypeCache::Get()).kSafeInteger, machine_representation::kWord32, UseInfo::CheckedSigned32AsWord32(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedUint64ToInt32, machine_representation::kWord64, (*TypeCache::Get()).kPositiveSafeInteger, machine_representation::kWord32, UseInfo::CheckedSigned32AsWord32(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt64, machine_representation::kFloat64, Type::Signed32(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt64, machine_representation::kFloat64, Type::Unsigned32(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kSafeInteger, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableInt64, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableInt64, machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kTruncateFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero, machine_representation::kWord64, UseInfo::Word64(kIdentifyZeros));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kTruncateFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero, machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kTruncateFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero, machine_representation::kWord64, UseInfo::new(machine_representation::kWord64, Truncation::Any(kIdentifyZeros, false), type_check_kind::kArrayIndex, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedFloat64ToInt64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero, machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kDistinguishZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToUint64, machine_representation::kFloat64, (*TypeCache::Get()).kDoubleRepresentableUint64, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedFloat64ToInt64, machine_representation::kFloat64, Type::Number(), machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt64ToFloat64, machine_representation::kWord64, Type::Signed32(), machine_representation::kFloat64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt64ToFloat64, machine_representation::kWord64, Type::Unsigned32(), machine_representation::kFloat64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt64ToFloat64, machine_representation::kWord64, (*TypeCache::Get()).kSafeInteger, machine_representation::kFloat64);
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToInt64,
            machine_representation::kFloat32,
            Type::Signed32(),
            machine_representation::kWord64,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToInt64,
            machine_representation::kFloat32,
            Type::Unsigned32(),
            machine_representation::kWord64,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToInt64,
            machine_representation::kFloat32,
            (*TypeCache::Get()).kDoubleRepresentableInt64,
            machine_representation::kWord64,
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kFloat32,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::Word64(kIdentifyZeros),
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kFloat32,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kFloat32,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::new(
                machine_representation::kWord64,
                Truncation::Any(kIdentifyZeros, false),
                type_check_kind::kArrayIndex,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kCheckedFloat64ToInt64,
            machine_representation::kFloat32,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::CheckedSigned64AsWord64(kDistinguishZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToUint64,
            machine_representation::kFloat32,
            (*TypeCache::Get()).kDoubleRepresentableUint64,
            machine_representation::kWord64,
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kCheckedFloat64ToInt64,
            machine_representation::kFloat32,
            Type::Number(),
            machine_representation::kWord64,
            UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeInt64ToFloat64,
            IrOpcode::kTruncateFloat64ToFloat32,
            machine_representation::kWord64,
            Type::Signed32(),
            machine_representation::kFloat32,
        );
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt64, machine_representation::kTagged, Type::Signed32(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt64, machine_representation::kTagged, Type::Unsigned32(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt64, machine_representation::kTagged, (*TypeCache::Get()).kSafeInteger, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt64, machine_representation::kTagged, (*TypeCache::Get()).kDoubleRepresentableInt64, machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt64, machine_representation::kTagged, (*TypeCache::Get()).kDoubleRepresentableInt64, machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeTaggedToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kTagged,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::Word64(kIdentifyZeros),
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeTaggedToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kTaggedPointer,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::Word64(kIdentifyZeros),
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeTaggedToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kTagged,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::CheckTwoChanges_UseInfo(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeTaggedToFloat64,
            IrOpcode::kTruncateFloat64ToInt64,
            machine_representation::kTaggedPointer,
            (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero,
            machine_representation::kWord64,
            UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()),
        );
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedTaggedToInt64, machine_representation::kTagged, (*TypeCache::Get()).kDoubleRepresentableInt64OrMinusZero, machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kDistinguishZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedSignedToInt64, machine_representation::kTaggedSigned, Type::SignedSmall(), machine_representation::kWord64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedTaggedToInt64, machine_representation::kTagged, Type::Number(), machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedTaggedToInt64, machine_representation::kTaggedPointer, Type::Number(), machine_representation::kWord64, UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, FeedbackSource::new()));
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kTruncateInt64ToInt32,
            IrOpcode::kChangeInt31ToTaggedSigned,
            machine_representation::kWord64,
            Type::Signed31(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kTruncateInt64ToInt32,
            IrOpcode::kChangeInt32ToTagged,
            machine_representation::kWord64,
            Type::Signed32(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kTruncateInt64ToInt32,
            IrOpcode::kChangeUint32ToTagged,
            machine_representation::kWord64,
            Type::Unsigned32(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt64ToTagged, machine_representation::kWord64, (*TypeCache::Get()).kSafeInteger, machine_representation::kTagged);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint64ToTagged, machine_representation::kWord64, (*TypeCache::Get()).kPositiveSafeInteger, machine_representation::kTagged);
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kTruncateInt64ToInt32,
            IrOpcode::kChangeInt31ToTaggedSigned,
            machine_representation::kWord64,
            Type::Signed31(),
            machine_representation::kTaggedSigned,
        );
        if SmiValuesAre32Bits() {
            RepresentationChangeTest::CheckTwoChanges(
                this as *mut RepresentationChangeTest,
                IrOpcode::kTruncateInt64ToInt32,
                IrOpcode::kChangeInt32ToTagged,
                machine_representation::kWord64,
                Type::Signed32(),
                machine_representation::kTaggedSigned,
            );
        }
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedInt64ToTaggedSigned, machine_representation::kWord64, (*TypeCache::Get()).kSafeInteger, machine_representation::kTaggedSigned, UseInfo::CheckedSignedSmallAsTaggedSigned(FeedbackSource::new(), kDistinguishZeros));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedUint64ToTaggedSigned, machine_representation::kWord64, (*TypeCache::Get()).kPositiveSafeInteger, machine_representation::kTaggedSigned, UseInfo::CheckedSignedSmallAsTaggedSigned(FeedbackSource::new(), kDistinguishZeros));
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeInt64ToFloat64,
            IrOpcode::kChangeFloat64ToTaggedPointer,
            machine_representation::kWord64,
            (*TypeCache::Get()).kSafeInteger,
            machine_representation::kTaggedPointer,
        );
    }
}

pub static RepresentationChangeTest_Word64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_Word64_Test_test_info_() {
    *RepresentationChangeTest_Word64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7f46_e7f46);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                407,
            ),
            __Cr_unique_ptr_7f46_e7f46::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_Word64_Test>>(TestFactoryImpl::<
                        RepresentationChangeTest_Word64_Test,
                    >::internal_new_df902(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_Word64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_SingleChanges_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_SingleChanges_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_SingleChanges_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_SingleChanges_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_SingleChanges_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_SingleChanges_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_SingleChanges_Test),
    pub Setup: unsafe fn(*mut RepresentationChangeTest_SingleChanges_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_SingleChanges_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_SingleChanges_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_SingleChanges_Test_vtable {
        destroy: RepresentationChangeTest_SingleChanges_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_SingleChanges_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_SingleChanges_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_SingleChanges_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_SingleChanges_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToBit, machine_representation::kTagged, Type::Boolean(), machine_representation::kBit);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeBitToTagged, machine_representation::kBit, Type::Boolean(), machine_representation::kTagged);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt31ToTaggedSigned, machine_representation::kWord32, Type::Signed31(), machine_representation::kTagged);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToTagged, machine_representation::kWord32, Type::Signed32(), machine_representation::kTagged);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint32ToTagged, machine_representation::kWord32, Type::Unsigned32(), machine_representation::kTagged);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToTagged, machine_representation::kFloat64, Type::Number(), machine_representation::kTagged);
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat64ToInt32,
            IrOpcode::kChangeInt31ToTaggedSigned,
            machine_representation::kFloat64,
            Type::Signed31(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat64ToInt32,
            IrOpcode::kChangeInt32ToTagged,
            machine_representation::kFloat64,
            Type::Signed32(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat64ToUint32,
            IrOpcode::kChangeUint32ToTagged,
            machine_representation::kFloat64,
            Type::Unsigned32(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt32, machine_representation::kTagged, Type::Signed32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToUint32, machine_representation::kTagged, Type::Unsigned32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToFloat64, machine_representation::kTagged, Type::Number(), machine_representation::kFloat64);
        RepresentationChangeTest::CheckChange(
            this as *mut RepresentationChangeTest,
            IrOpcode::kTruncateTaggedToFloat64,
            machine_representation::kTagged,
            Type::NumberOrUndefined(),
            UseInfo::new(
                machine_representation::kFloat64,
                Truncation::OddballAndBigIntToNumber(kDistinguishZeros),
                type_check_kind::kNone,
                FeedbackSource::new(),
            ),
        );
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToFloat64, machine_representation::kTagged, Type::Signed31(), machine_representation::kFloat64);
        // Int32,Uint32 <-> Float64 are actually machine conversions.
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToFloat64, machine_representation::kWord32, Type::Signed32(), machine_representation::kFloat64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToFloat64, machine_representation::kWord32, Type::Signed32OrMinusZero(), machine_representation::kFloat64, UseInfo::new(machine_representation::kFloat64, Truncation::Any(kIdentifyZeros, false), type_check_kind::kNone, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeUint32ToFloat64, machine_representation::kWord32, Type::Unsigned32(), machine_representation::kFloat64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt32, machine_representation::kFloat64, Type::Signed32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToUint32, machine_representation::kFloat64, Type::Unsigned32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kTruncateFloat64ToFloat32, machine_representation::kFloat64, Type::Number(), machine_representation::kFloat32);
        // Int32,Uint32 <-> Float32 require two changes.
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeInt32ToFloat64,
            IrOpcode::kTruncateFloat64ToFloat32,
            machine_representation::kWord32,
            Type::Signed32(),
            machine_representation::kFloat32,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeUint32ToFloat64,
            IrOpcode::kTruncateFloat64ToFloat32,
            machine_representation::kWord32,
            Type::Unsigned32(),
            machine_representation::kFloat32,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToInt32,
            machine_representation::kFloat32,
            Type::Signed32(),
            machine_representation::kWord32,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToUint32,
            machine_representation::kFloat32,
            Type::Unsigned32(),
            machine_representation::kWord32,
        );
        // Float32 <-> Tagged require two changes.
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kChangeFloat64ToTagged,
            machine_representation::kFloat32,
            Type::Number(),
            machine_representation::kTagged,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeTaggedToFloat64,
            IrOpcode::kTruncateFloat64ToFloat32,
            machine_representation::kTagged,
            Type::Number(),
            machine_representation::kFloat32,
        );
    }
}

pub static RepresentationChangeTest_SingleChanges_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_SingleChanges_Test_test_info_() {
    *RepresentationChangeTest_SingleChanges_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3efd_f3efd);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleChanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                644,
            ),
            __Cr_unique_ptr_3efd_f3efd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_SingleChanges_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_SingleChanges_Test>::internal_new_2dd49(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_SingleChanges_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_SignednessInWord32_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_SignednessInWord32_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_SignednessInWord32_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_SignednessInWord32_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_SignednessInWord32_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_SignednessInWord32_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_SignednessInWord32_Test),
    pub Setup:
        unsafe fn(*mut RepresentationChangeTest_SignednessInWord32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_SignednessInWord32_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_SignednessInWord32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_SignednessInWord32_Test_vtable {
        destroy: RepresentationChangeTest_SignednessInWord32_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_SignednessInWord32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_SignednessInWord32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_SignednessInWord32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_SignednessInWord32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToInt32, machine_representation::kTagged, Type::Signed32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeTaggedToUint32, machine_representation::kTagged, Type::Unsigned32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeInt32ToFloat64, machine_representation::kWord32, Type::Signed32(), machine_representation::kFloat64);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_05438(this as *mut RepresentationChangeTest, IrOpcode::kChangeFloat64ToInt32, machine_representation::kFloat64, Type::Signed32(), machine_representation::kWord32);
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kTruncateFloat64ToWord32, machine_representation::kFloat64, Type::Number(), machine_representation::kWord32, UseInfo::new(machine_representation::kWord32, Truncation::Word32(), type_check_kind::kNone, FeedbackSource::new()));
        RepresentationChangeTest::representation_change_unittest_CheckChange_Value_MachineRepresentation_Type_MachineReprese_3d317(this as *mut RepresentationChangeTest, IrOpcode::kCheckedTruncateTaggedToWord32, machine_representation::kTagged, Type::NonInternal(), machine_representation::kWord32, UseInfo::CheckedNumberOrOddballAsWord32(FeedbackSource::new()));
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeInt32ToFloat64,
            IrOpcode::kTruncateFloat64ToFloat32,
            machine_representation::kWord32,
            Type::Signed32(),
            machine_representation::kFloat32,
        );
        RepresentationChangeTest::CheckTwoChanges(
            this as *mut RepresentationChangeTest,
            IrOpcode::kChangeFloat32ToFloat64,
            IrOpcode::kTruncateFloat64ToWord32,
            machine_representation::kFloat32,
            Type::Number(),
            machine_representation::kWord32,
        );
        RepresentationChangeTest::CheckChange(
            this as *mut RepresentationChangeTest,
            IrOpcode::kCheckedUint32ToInt32,
            machine_representation::kWord32,
            Type::Unsigned32(),
            UseInfo::CheckedSigned32AsWord32(kIdentifyZeros, FeedbackSource::new()),
        );
    }
}

pub static RepresentationChangeTest_SignednessInWord32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_SignednessInWord32_Test_test_info_() {
    *RepresentationChangeTest_SignednessInWord32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5de);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignednessInWord32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                732,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                732,
            ),
            unique_ptr_f5de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_SignednessInWord32_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_SignednessInWord32_Test>::internal_new_191a9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_SignednessInWord32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_MinusZeroCheck_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_MinusZeroCheck_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_MinusZeroCheck_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_MinusZeroCheck_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_MinusZeroCheck_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_MinusZeroCheck_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_MinusZeroCheck_Test),
    pub Setup: unsafe fn(*mut RepresentationChangeTest_MinusZeroCheck_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_MinusZeroCheck_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_MinusZeroCheck_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_MinusZeroCheck_Test_vtable {
        destroy: RepresentationChangeTest_MinusZeroCheck_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_MinusZeroCheck_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_MinusZeroCheck_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_MinusZeroCheck_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_MinusZeroCheck_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RepresentationChangeTest::TestMinusZeroCheck(
            this as *mut RepresentationChangeTest,
            IrOpcode::kCheckedFloat64ToInt32,
            Type::NumberOrOddball(),
        );
        // PlainNumber cannot be minus zero so the minus zero check should be
        // eliminated.
        RepresentationChangeTest::TestMinusZeroCheck(
            this as *mut RepresentationChangeTest,
            IrOpcode::kCheckedFloat64ToInt32,
            Type::PlainNumber(),
        );
    }
}

pub static RepresentationChangeTest_MinusZeroCheck_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_MinusZeroCheck_Test_test_info_() {
    *RepresentationChangeTest_MinusZeroCheck_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_549f);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinusZeroCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                765,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                765,
            ),
            unique_ptr_549f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_MinusZeroCheck_Test>>(
                    TestFactoryImpl::<RepresentationChangeTest_MinusZeroCheck_Test>::internal_new_733d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_MinusZeroCheck_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_Nops_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_Nops_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_Nops_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_Nops_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_Nops_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_Nops_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_Nops_Test),
    pub Setup: unsafe fn(*mut RepresentationChangeTest_Nops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_Nops_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_Nops_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_Nops_Test_vtable {
        destroy: RepresentationChangeTest_Nops_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_Nops_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_Nops_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_Nops_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_Nops_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        // X -> X is always a nop for any single representation X.
        let mut i: usize = 0;
        while i < rt::len(kMachineTypes.p()) {
            RepresentationChangerTester::CheckNop(
                r,
                (*(kMachineTypes.p() as *const MachineType).add(i)).representation(),
                Type::Number(),
                (*(kMachineTypes.p() as *const MachineType).add(i)).representation(),
            );
            i = i.wrapping_add(1);
        }
        // 32-bit floats.
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kFloat32,
            Type::Number(),
            machine_representation::kFloat32,
        );
        // 32-bit words can be used as smaller word sizes and vice versa, because
        // loads from memory implicitly sign or zero extend the value to the
        // full machine word size, and stores implicitly truncate.
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kWord32,
            Type::Signed32(),
            machine_representation::kWord8,
        );
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kWord32,
            Type::Signed32(),
            machine_representation::kWord16,
        );
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kWord32,
            Type::Signed32(),
            machine_representation::kWord32,
        );
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kWord8,
            Type::Signed32(),
            machine_representation::kWord32,
        );
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kWord16,
            Type::Signed32(),
            machine_representation::kWord32,
        );
        // kRepBit (result of comparison) is implicitly a wordish thing.
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kBit,
            Type::Boolean(),
            machine_representation::kWord8,
        );
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kBit,
            Type::Boolean(),
            machine_representation::kWord16,
        );
        RepresentationChangerTester::CheckNop(
            r,
            machine_representation::kBit,
            Type::Boolean(),
            machine_representation::kWord32,
        );
    }
}

pub static RepresentationChangeTest_Nops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_Nops_Test_test_info_() {
    *RepresentationChangeTest_Nops_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd1e);
        string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Nops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RepresentationChangeTest(),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                772,
            ),
            SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                772,
            ),
            unique_ptr_bd1e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_Nops_Test>>(TestFactoryImpl::<
                    RepresentationChangeTest_Nops_Test,
                >::internal_new_54492(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationChangeTest_Nops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_TypeErrors_Test {
    pub base: RepresentationChangeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationChangeTest_TypeErrors_Test_vtable {
    pub destroy: unsafe fn(*mut RepresentationChangeTest_TypeErrors_Test),
    pub delete: unsafe fn(*mut RepresentationChangeTest_TypeErrors_Test),
    pub SetUp: unsafe fn(*mut RepresentationChangeTest_TypeErrors_Test),
    pub TearDown: unsafe fn(*mut RepresentationChangeTest_TypeErrors_Test),
    pub TestBody: unsafe fn(*mut RepresentationChangeTest_TypeErrors_Test),
    pub Setup: unsafe fn(*mut RepresentationChangeTest_TypeErrors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RepresentationChangeTest_TypeErrors_Test_VTABLE: rt::Const<(
    rt::VTable<RepresentationChangeTest_TypeErrors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationChangeTest_TypeErrors_Test_vtable {
        destroy: RepresentationChangeTest_TypeErrors_Test::dtor,
        delete: |p0| unsafe {
            RepresentationChangeTest_TypeErrors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RepresentationChangeTest_TypeErrors_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RepresentationChangeTest_TypeErrors_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RepresentationChangeTest::ctor(this as *mut RepresentationChangeTest);
        *(this as *mut *const rt::Table) =
            &raw const RepresentationChangeTest_TypeErrors_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(r, RepresentationChangerTester);
        RepresentationChangerTester::ctor(
            r,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            0,
        );
        let _r = rt::guard(r);
        // Floats cannot be implicitly converted to/from comparison conditions.
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kBit,
            Type::Number(),
            machine_representation::kFloat32,
        );
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kBit,
            Type::Boolean(),
            machine_representation::kFloat32,
        );
        // Word64 is internal and shouldn't be implicitly converted.
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kWord64,
            Type::Internal(),
            machine_representation::kTagged,
        );
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kTagged,
            Type::Number(),
            machine_representation::kWord64,
        );
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kTagged,
            Type::Boolean(),
            machine_representation::kWord64,
        );
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kWord64,
            Type::Internal(),
            machine_representation::kWord32,
        );
        RepresentationChangerTester::CheckTypeError(
            r,
            machine_representation::kWord32,
            Type::Number(),
            machine_representation::kWord64,
        );
    }
}

pub static RepresentationChangeTest_TypeErrors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RepresentationChangeTest_TypeErrors_Test_test_info_() {
    *RepresentationChangeTest_TypeErrors_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_df42);
            string::ctor_0(t_1.p(), c"RepresentationChangeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TypeErrors".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_RepresentationChangeTest(),
                SuiteApiResolver::<RepresentationChangeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                    808,
                ),
                SuiteApiResolver::<RepresentationChangeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/representation-change-unittest.cc".as_ptr(),
                    808,
                ),
                unique_ptr_df42::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RepresentationChangeTest_TypeErrors_Test>>(
                        TestFactoryImpl::<RepresentationChangeTest_TypeErrors_Test>::internal_new_ca9a3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RepresentationChangeTest_TypeErrors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RepresentationChangeTest::dtor(this as *mut RepresentationChangeTest); }
}
