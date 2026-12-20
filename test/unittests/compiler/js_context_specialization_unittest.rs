// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-context-specialization-unittest.cc

use crate::include::v8_maybe::{Just_OuterContext, Maybe_OuterContext, Nothing_OuterContext};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{FUNCTION_SCOPE, branch_hint};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer};
use crate::src::compiler::js_context_specialization::{JSContextSpecialization, OuterContext};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_Context};
use crate::src::compiler::js_operator::{ContextAccessOf, JSOperatorBuilder};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::CmpEQImpl_Value_Value;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_HeapObject, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Object,
    DirectHandle_ScopeInfo, Handle_Context,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_ScopeInfo, MaybeHandle_JSFunction};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::Cast_Context_HeapObject_Tagged;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::{IsNaN, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::js_heap_broker_base::{CanonicalHandles, JSHeapBrokerTestBase};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_1712_712_81712, __Cr_unique_ptr_8f67_a8f67, __Cr_unique_ptr_9695_59695, make_unique_25e3,
    make_unique_396f, make_unique_412d, make_unique_4672, make_unique_5e3a, make_unique_6a23, make_unique_90e0,
    make_unique_99f4, make_unique_a6b1, make_unique_b629, make_unique_c5dc, unique_ptr_2451, unique_ptr_2a97,
    unique_ptr_354a, unique_ptr_49fc, unique_ptr_8229, unique_ptr_9037, unique_ptr_ac86, unique_ptr_ad5f,
    unique_ptr_bd72, unique_ptr_f1d7,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_7f8a, CmpEQImpl_Field_i32, CmpEQImpl_Node_ptr_Node_ptr, CmpEQImpl_b471, CmpEQImpl_d221,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContextAndZone, SuiteApiResolver_TestWithNativeContextAndZone,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSpecializationTester {
    pub base: JSHeapBrokerTestBase,
    pub isolate_: *mut Isolate,
    pub dependencies_: CompilationDependencies,
    pub tick_counter_: TickCounter,
    pub graph_: *mut TFGraph,
    pub common_: CommonOperatorBuilder,
    pub javascript_: JSOperatorBuilder,
    pub machine_: MachineOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
    pub jsgraph_: JSGraph,
    pub reducer_: GraphReducer,
    pub spec_: JSContextSpecialization,
}

impl rt::Destroy for ContextSpecializationTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextSpecializationTester) { ContextSpecializationTester::dtor(this) }
}

impl ContextSpecializationTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSContextSpecialization::dtor(&raw mut (*this).spec_);
        GraphReducer::dtor(&raw mut (*this).reducer_);
        JSGraph::dtor(&raw mut (*this).jsgraph_);
        CompilationDependencies::dtor(&raw mut (*this).dependencies_);
        JSHeapBrokerTestBase::dtor(this as *mut JSHeapBrokerTestBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, mut zone: *mut Zone, context: Maybe_OuterContext) {
        JSHeapBrokerTestBase::ctor(this as *mut JSHeapBrokerTestBase, isolate, zone);
        (*this).isolate_ = isolate;
        CompilationDependencies::ctor(
            &raw mut (*this).dependencies_,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            zone,
        );
        (*this).tick_counter_ = TickCounter::new();
        (*this).graph_ = Zone::New_TFGraph_Zone_ptr_ref(zone, &raw mut zone);
        CommonOperatorBuilder::ctor(&raw mut (*this).common_, zone);
        JSOperatorBuilder::ctor(&raw mut (*this).javascript_, zone);
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        SimplifiedOperatorBuilder::ctor(&raw mut (*this).simplified_, zone);
        JSGraph::ctor(
            &raw mut (*this).jsgraph_,
            isolate,
            Self::graph(this),
            Self::common(this),
            &raw mut (*this).javascript_,
            &raw mut (*this).simplified_,
            &raw mut (*this).machine_,
        );
        GraphReducer::ctor(
            &raw mut (*this).reducer_,
            zone,
            Self::graph(this),
            &raw mut (*this).tick_counter_,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        (*this).spec_ = JSContextSpecialization::new(
            &raw mut (*this).reducer_ as *mut AdvancedReducer_Editor,
            Self::jsgraph(this),
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            context,
            MaybeHandle_JSFunction::new(),
        );
    }

    #[inline]
    pub unsafe fn ctor_CanonicalHandles_ref(
        this: *mut Self,
        isolate: *mut Isolate,
        mut zone: *mut Zone,
        context: Maybe_OuterContext,
        handles: *mut CanonicalHandles,
    ) {
        JSHeapBrokerTestBase::ctor_CanonicalHandles_ref(this as *mut JSHeapBrokerTestBase, isolate, zone, handles);
        (*this).isolate_ = isolate;
        CompilationDependencies::ctor(
            &raw mut (*this).dependencies_,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            zone,
        );
        (*this).tick_counter_ = TickCounter::new();
        (*this).graph_ = Zone::New_TFGraph_Zone_ptr_ref(zone, &raw mut zone);
        CommonOperatorBuilder::ctor(&raw mut (*this).common_, zone);
        JSOperatorBuilder::ctor(&raw mut (*this).javascript_, zone);
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        SimplifiedOperatorBuilder::ctor(&raw mut (*this).simplified_, zone);
        JSGraph::ctor(
            &raw mut (*this).jsgraph_,
            isolate,
            Self::graph(this),
            Self::common(this),
            &raw mut (*this).javascript_,
            &raw mut (*this).simplified_,
            &raw mut (*this).machine_,
        );
        GraphReducer::ctor(
            &raw mut (*this).reducer_,
            zone,
            Self::graph(this),
            &raw mut (*this).tick_counter_,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        (*this).spec_ = JSContextSpecialization::new(
            &raw mut (*this).reducer_ as *mut AdvancedReducer_Editor,
            Self::jsgraph(this),
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            context,
            MaybeHandle_JSFunction::new(),
        );
    }

    #[inline]
    pub unsafe fn spec_(this: *mut Self) -> *mut JSContextSpecialization { &raw mut (*this).spec_ }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript_ }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph_ }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { (*this).graph_ }

    pub unsafe fn CheckChangesToValue(this: *mut Self, node: *mut Node, expected_value: DirectHandle_HeapObject) {
        let r = JSContextSpecialization::Reduce(Self::spec_(this), node);
        rt::check!(r.Changed(), V8_Fatal, c"r.Changed()");
        let match_ = HeapObjectMatcher::new(r.replacement());
        rt::check!(
            ValueMatcher_Handle_HeapObject_25::HasResolvedValue(&raw const match_.base),
            V8_Fatal,
            c"match.HasResolvedValue()"
        );
        let _cmp = CmpEQImpl_b471(
            (*ValueMatcher_Handle_HeapObject_25::ResolvedValue(&raw const match_.base)).op_deref(),
            expected_value.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*match.ResolvedValue() == *expected_value");
    }

    pub unsafe fn CheckContextInputAndDepthChanges_DirectHandle_Context(
        this: *mut Self,
        node: *mut Node,
        expected_new_context_object: DirectHandle_Context,
        expected_new_depth: usize,
    ) {
        let access = *ContextAccessOf(Node::op(node));
        let expected_control = NodeProperties::GetControlInput(node, 0);
        let r = JSContextSpecialization::Reduce(Self::spec_(this), node);
        rt::check!(r.Changed(), V8_Fatal, c"r.Changed()");
        let new_context = NodeProperties::GetContextInput(r.replacement());
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kHeapConstant, Node::opcode(new_context));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kHeapConstant == new_context->opcode()");
        let match_ = HeapObjectMatcher::new(new_context);
        let _cmp = CmpEQImpl_7f8a(
            Cast_Context_HeapObject_Tagged(
                (*ValueMatcher_Handle_HeapObject_25::ResolvedValue(&raw const match_.base)).op_deref(),
                SourceLocation::CurrentIfDebug(),
            ),
            expected_new_context_object.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Context>(*match.ResolvedValue()) == *expected_new_context_object");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(NodeProperties::GetControlInput(r.replacement(), 0), expected_control);
        rt::check!(_cmp, V8_Fatal, c"NodeProperties::GetControlInput(r.replacement()) == expected_control");
        let new_access = *ContextAccessOf(Node::op(r.replacement()));
        let _cmp = CmpEQImpl_usize_usize(new_access.depth(), expected_new_depth);
        rt::check!(_cmp, V8_Fatal, c"new_access.depth() == expected_new_depth");
        let _cmp = CmpEQImpl_usize_usize(new_access.index(), access.index());
        rt::check!(_cmp, V8_Fatal, c"new_access.index() == access.index()");
        let _cmp = CmpEQImpl_bool_bool(new_access.immutable(), access.immutable());
        rt::check!(_cmp, V8_Fatal, c"new_access.immutable() == access.immutable()");
    }

    pub unsafe fn CheckContextInputAndDepthChanges(
        this: *mut Self,
        node: *mut Node,
        expected_new_context: *mut Node,
        expected_new_depth: usize,
    ) {
        let access = *ContextAccessOf(Node::op(node));
        let expected_control = NodeProperties::GetControlInput(node, 0);
        let r = JSContextSpecialization::Reduce(Self::spec_(this), node);
        rt::check!(r.Changed(), V8_Fatal, c"r.Changed()");
        let new_context = NodeProperties::GetContextInput(r.replacement());
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(new_context, expected_new_context);
        rt::check!(_cmp, V8_Fatal, c"new_context == expected_new_context");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(NodeProperties::GetControlInput(r.replacement(), 0), expected_control);
        rt::check!(_cmp, V8_Fatal, c"NodeProperties::GetControlInput(r.replacement()) == expected_control");
        let new_access = *ContextAccessOf(Node::op(r.replacement()));
        let _cmp = CmpEQImpl_usize_usize(new_access.depth(), expected_new_depth);
        rt::check!(_cmp, V8_Fatal, c"new_access.depth() == expected_new_depth");
        let _cmp = CmpEQImpl_usize_usize(new_access.index(), access.index());
        rt::check!(_cmp, V8_Fatal, c"new_access.index() == access.index()");
        let _cmp = CmpEQImpl_bool_bool(new_access.immutable(), access.immutable());
        rt::check!(_cmp, V8_Fatal, c"new_access.immutable() == access.immutable()");
    }
}

pub unsafe fn NewContextForTesting(isolate: *mut Isolate, previous: DirectHandle_Context) -> Handle_Context {
    let scope_info = ScopeInfo::CreateForWithScope(isolate, MaybeDirectHandle_ScopeInfo::new());
    let extension = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory(isolate)));
    Factory::NewWithContext(
        Isolate::factory(isolate),
        previous,
        scope_info,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(extension),
    )
}

pub unsafe fn NewCanonicalContextForTesting(
    t: *mut ContextSpecializationTester,
    previous: DirectHandle_Context,
) -> Handle_Context {
    let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(JSHeapBrokerTestBase::CanonicalHandle_ScopeInfo(
        t as *mut JSHeapBrokerTestBase,
        ScopeInfo::CreateForWithScope(ContextSpecializationTester::isolate(t), MaybeDirectHandle_ScopeInfo::new())
            .op_deref(),
    ));
    let extension = DirectHandle_JSObject::new_JSObject(JSHeapBrokerTestBase::CanonicalHandle_JSObject(
        t as *mut JSHeapBrokerTestBase,
        Factory::NewJSObjectWithNullProto(Isolate::factory(ContextSpecializationTester::isolate(t))).op_deref(),
    ));
    JSHeapBrokerTestBase::CanonicalHandle_Context(
        t as *mut JSHeapBrokerTestBase,
        Factory::NewWithContext(
            Isolate::factory(ContextSpecializationTester::isolate(t)),
            previous,
            scope_info,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(extension),
        )
        .op_deref(),
    )
}

pub const slot_index: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Nothing_OuterContext(),
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        // Make a context and initialize it a bit for this test.
        let native = Handle_Context::new_NativeContext(JSHeapBrokerTestBase::CanonicalHandle_NativeContext(
            t as *mut JSHeapBrokerTestBase,
            Factory::NewNativeContext(ContextSpecializationTester::factory(t)).op_deref(),
        ));
        let subcontext1 = DirectHandle_Context::new_Context(NewCanonicalContextForTesting(
            t,
            DirectHandle_Context::new_Context(native),
        ));
        let subcontext2 = NewCanonicalContextForTesting(t, subcontext1);
        let expected = DirectHandle_Object::new_String_(JSHeapBrokerTestBase::CanonicalHandle_String_(
            t as *mut JSHeapBrokerTestBase,
            Factory::InternalizeUtf8String(
                ContextSpecializationTester::factory(t),
                string_view { __data_: c"gboy!".as_ptr(), __size_: 5 },
            )
            .op_deref(),
        ));
        let slot: i32 = 5;
        Context::SetNoCell(native.op_arrow().op_arrow(), slot, expected.op_deref(), UPDATE_WRITE_BARRIER);
        let const_context = JSGraph::ConstantNoHole_ObjectRef(
            ContextSpecializationTester::jsgraph(t),
            MakeRef_Context(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase), native).base.base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let deep_const_context = JSGraph::ConstantNoHole_ObjectRef(
            ContextSpecializationTester::jsgraph(t),
            MakeRef_Context(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase), subcontext2).base.base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let param_context = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Branch(
                ContextSpecializationTester::common(t),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            param_context,
            start,
        );
        let control = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::IfTrue(ContextSpecializationTester::common(t)),
            branch,
        );
        // Mutable slot, constant context, depth = 0 => do nothing.
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(ContextSpecializationTester::javascript(t), 0, 0, false),
            const_context,
            start,
            control,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(!r.Changed(), V8_Fatal, c"!r.Changed()");
        // Mutable slot, non-constant context, depth = 0 => do nothing.
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(ContextSpecializationTester::javascript(t), 0, 0, false),
            param_context,
            start,
            control,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(!r.Changed(), V8_Fatal, c"!r.Changed()");
        // Mutable slot, constant context, depth > 0 => fold-in parent context.
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                Context::GLOBAL_EVAL_FUN_INDEX as usize,
                false,
            ),
            deep_const_context,
            start,
            control,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(r.Changed(), V8_Fatal, c"r.Changed()");
        let new_context_input = NodeProperties::GetContextInput(r.replacement());
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kHeapConstant, Node::opcode(new_context_input));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kHeapConstant == new_context_input->opcode()");
        let match_ = HeapObjectMatcher::new(new_context_input);
        let _cmp = CmpEQImpl_7f8a(
            native.op_deref(),
            Cast_Context_HeapObject_Tagged(
                (*ValueMatcher_Handle_HeapObject_25::ResolvedValue(&raw const match_.base)).op_deref(),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*native == Cast<Context>(*match.ResolvedValue())");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(control, NodeProperties::GetControlInput(r.replacement(), 0));
        rt::check!(_cmp, V8_Fatal, c"control == NodeProperties::GetControlInput(r.replacement())");
        let access = *ContextAccessOf(Node::op(r.replacement()));
        let _cmp = CmpEQImpl_Field_i32(Context::GLOBAL_EVAL_FUN_INDEX, access.index() as i32);
        rt::check!(_cmp, V8_Fatal, c"Context::GLOBAL_EVAL_FUN_INDEX == static_cast<int>(access.index())");
        let _cmp = CmpEQImpl_i32_i32(0, access.depth() as i32);
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(access.depth())");
        let _cmp = CmpEQImpl_bool_bool(false, access.immutable());
        rt::check!(_cmp, V8_Fatal, c"false == access.immutable()");
        // Immutable slot, constant context, depth = 0 => specialize.
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(ContextSpecializationTester::javascript(t), 0, slot as usize, true),
            const_context,
            start,
            control,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(r.Changed(), V8_Fatal, c"r.Changed()");
        rt::check!(r.replacement() != load, V8_Fatal, c"r.replacement() != load");
        let match_ = HeapObjectMatcher::new(r.replacement());
        rt::check!(
            ValueMatcher_Handle_HeapObject_25::HasResolvedValue(&raw const match_.base),
            V8_Fatal,
            c"match.HasResolvedValue()"
        );
        let _cmp = CmpEQImpl_d221(
            expected.op_deref(),
            (*ValueMatcher_Handle_HeapObject_25::ResolvedValue(&raw const match_.base)).op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*expected == *match.ResolvedValue()");
        // Clean up so that verifiers don't complain.
        Context::SetNoCell(
            native.op_arrow().op_arrow(),
            slot,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            UPDATE_WRITE_BARRIER,
        );
    }
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9695_59695);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSLoadContextNoCell0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                166,
            ),
            __Cr_unique_ptr_9695_59695::release({
                *t_4.p() = make_unique_412d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Nothing_OuterContext(),
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::CreateFunctionContext(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            FUNCTION_SCOPE,
        );
        let context0 = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Branch(
                ContextSpecializationTester::common(t),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            context0,
            start,
        );
        let control = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::IfTrue(ContextSpecializationTester::common(t)),
            branch,
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context1, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context1, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context0, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context0, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context0, 1);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context0, 1);
    }
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad5f);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSLoadContextNoCell1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_ad5f::release({
                *t_4.p() = make_unique_90e0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Nothing_OuterContext(),
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::CreateFunctionContext(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            FUNCTION_SCOPE,
        );
        let slot_value0 = DirectHandle_HeapObject::new_String_(JSHeapBrokerTestBase::CanonicalHandle_String_(
            t as *mut JSHeapBrokerTestBase,
            Factory::InternalizeUtf8String(
                ContextSpecializationTester::factory(t),
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
            )
            .op_deref(),
        ));
        let slot_value1 = DirectHandle_HeapObject::new_String_(JSHeapBrokerTestBase::CanonicalHandle_String_(
            t as *mut JSHeapBrokerTestBase,
            Factory::InternalizeUtf8String(
                ContextSpecializationTester::factory(t),
                string_view { __data_: c"1".as_ptr(), __size_: 1 },
            )
            .op_deref(),
        ));
        let context_object0 =
            DirectHandle_Context::new_NativeContext(JSHeapBrokerTestBase::CanonicalHandle_NativeContext(
                t as *mut JSHeapBrokerTestBase,
                Factory::NewNativeContext(ContextSpecializationTester::factory(t)).op_deref(),
            ));
        let context_object1 = NewCanonicalContextForTesting(t, context_object0);
        Context::set_extension(
            context_object0.op_arrow().op_arrow().op_arrow(),
            slot_value0.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context_object1.op_arrow().op_arrow(), slot_value1.op_deref(), UPDATE_WRITE_BARRIER);
        let context0 = JSGraph::ConstantNoHole_ObjectRef(
            ContextSpecializationTester::jsgraph(t),
            MakeRef_Context(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase), context_object1).base.base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let context1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let param = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Branch(
                ContextSpecializationTester::common(t),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            param,
            start,
        );
        let control = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::IfTrue(ContextSpecializationTester::common(t)),
            branch,
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context1, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context1, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context0, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                Context::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckChangesToValue(t, load, slot_value1);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges_DirectHandle_Context(t, load, context_object0, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                Context::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckChangesToValue(t, load, slot_value0);
    }
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a97);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSLoadContextNoCell2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                322,
            ),
            unique_ptr_2a97::release({
                *t_4.p() = make_unique_25e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let slot_value0 = DirectHandle_HeapObject::new_String_(Factory::InternalizeUtf8String(
            TestWithNativeContext::factory(this as *const TestWithNativeContext),
            string_view { __data_: c"0".as_ptr(), __size_: 1 },
        ));
        let slot_value1 = DirectHandle_HeapObject::new_String_(Factory::InternalizeUtf8String(
            TestWithNativeContext::factory(this as *const TestWithNativeContext),
            string_view { __data_: c"1".as_ptr(), __size_: 1 },
        ));
        let mut canonical_handles = CanonicalHandles::new(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        let context_object0 = DirectHandle_Context::new_NativeContext(CanonicalHandles::Create_NativeContext(
            &raw mut canonical_handles,
            Factory::NewNativeContext(TestWithNativeContext::factory(this as *const TestWithNativeContext)),
        ));
        let context_object1 = CanonicalHandles::Create_Context(
            &raw mut canonical_handles,
            NewContextForTesting(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), context_object0),
        );
        Context::set_extension(
            context_object0.op_arrow().op_arrow().op_arrow(),
            slot_value0.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context_object1.op_arrow().op_arrow(), slot_value1.op_deref(), UPDATE_WRITE_BARRIER);
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor_CanonicalHandles_ref(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Just_OuterContext(OuterContext::new_Handle_Context(context_object1, 0)),
            &raw mut canonical_handles,
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 2),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::CreateFunctionContext(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            FUNCTION_SCOPE,
        );
        let context0 = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Branch(
                ContextSpecializationTester::common(t),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            context0,
            start,
        );
        let control = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::IfTrue(ContextSpecializationTester::common(t)),
            branch,
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context1, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                slot_index as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, load, context1, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges_DirectHandle_Context(
            t,
            load,
            DirectHandle_Context::new_Context(context_object1),
            0,
        );
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                Context::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckChangesToValue(t, load, slot_value1);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                slot_index as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges_DirectHandle_Context(t, load, context_object0, 0);
        let load = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::LoadContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                Context::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::CheckChangesToValue(t, load, slot_value0);
    }
}

pub static JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1d7);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSLoadContextNoCell3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    417,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                417,
            ),
            unique_ptr_f1d7::release({
                *t_4.p() = __Cr_make_unique_1712_712_81712();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSLoadContextNoCell3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Nothing_OuterContext(),
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        // Make a context and initialize it a bit for this test.
        let native = Handle_Context::new_NativeContext(JSHeapBrokerTestBase::CanonicalHandle_NativeContext(
            t as *mut JSHeapBrokerTestBase,
            Factory::NewNativeContext(ContextSpecializationTester::factory(t)).op_deref(),
        ));
        let subcontext1 = DirectHandle_Context::new_Context(NewCanonicalContextForTesting(
            t,
            DirectHandle_Context::new_Context(native),
        ));
        let subcontext2 = NewCanonicalContextForTesting(t, subcontext1);
        let expected = DirectHandle_Object::new_String_(JSHeapBrokerTestBase::CanonicalHandle_String_(
            t as *mut JSHeapBrokerTestBase,
            Factory::InternalizeUtf8String(
                ContextSpecializationTester::factory(t),
                string_view { __data_: c"gboy!".as_ptr(), __size_: 5 },
            )
            .op_deref(),
        ));
        let slot: i32 = 5;
        Context::SetNoCell(native.op_arrow().op_arrow(), slot, expected.op_deref(), UPDATE_WRITE_BARRIER);
        let const_context = JSGraph::ConstantNoHole_ObjectRef(
            ContextSpecializationTester::jsgraph(t),
            MakeRef_Context(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase), native).base.base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let deep_const_context = JSGraph::ConstantNoHole_ObjectRef(
            ContextSpecializationTester::jsgraph(t),
            MakeRef_Context(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase), subcontext2).base.base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let param_context = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        // Mutable slot, constant context, depth = 0 => do nothing.
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 0, 0),
            const_context,
            const_context,
            start,
            start,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(!r.Changed(), V8_Fatal, c"!r.Changed()");
        // Mutable slot, non-constant context, depth = 0 => do nothing.
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 0, 0),
            param_context,
            param_context,
            start,
            start,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(!r.Changed(), V8_Fatal, c"!r.Changed()");
        // Immutable slot, constant context, depth = 0 => do nothing.
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 0, slot as usize),
            const_context,
            const_context,
            start,
            start,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(!r.Changed(), V8_Fatal, c"!r.Changed()");
        // Mutable slot, constant context, depth > 0 => fold-in parent context.
        let load = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                Context::GLOBAL_EVAL_FUN_INDEX as usize,
            ),
            deep_const_context,
            deep_const_context,
            start,
            start,
        );
        let r = JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), load);
        rt::check!(r.Changed(), V8_Fatal, c"r.Changed()");
        let new_context_input = NodeProperties::GetContextInput(r.replacement());
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kHeapConstant, Node::opcode(new_context_input));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kHeapConstant == new_context_input->opcode()");
        let match_ = HeapObjectMatcher::new(new_context_input);
        let _cmp = CmpEQImpl_7f8a(
            native.op_deref(),
            Cast_Context_HeapObject_Tagged(
                (*ValueMatcher_Handle_HeapObject_25::ResolvedValue(&raw const match_.base)).op_deref(),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*native == Cast<Context>(*match.ResolvedValue())");
        let access = *ContextAccessOf(Node::op(r.replacement()));
        let _cmp = CmpEQImpl_Field_i32(Context::GLOBAL_EVAL_FUN_INDEX, access.index() as i32);
        rt::check!(_cmp, V8_Fatal, c"Context::GLOBAL_EVAL_FUN_INDEX == static_cast<int>(access.index())");
        let _cmp = CmpEQImpl_i32_i32(0, access.depth() as i32);
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(access.depth())");
        let _cmp = CmpEQImpl_bool_bool(false, access.immutable());
        rt::check!(_cmp, V8_Fatal, c"false == access.immutable()");
        // Clean up so that verifiers don't complain.
        Context::SetNoCell(
            native.op_arrow().op_arrow(),
            slot,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            UPDATE_WRITE_BARRIER,
        );
    }
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9037);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSStoreContextNoCell0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                511,
            ),
            unique_ptr_9037::release({
                *t_4.p() = make_unique_c5dc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Nothing_OuterContext(),
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::CreateFunctionContext(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            FUNCTION_SCOPE,
        );
        let context0 = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 0, slot_index as usize),
            context2,
            context2,
            start,
            start,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), store).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(store).Changed()"
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 1, slot_index as usize),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, store, context1, 0);
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 2, slot_index as usize),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, store, context0, 0);
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(ContextSpecializationTester::javascript(t), 3, slot_index as usize),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, store, context0, 1);
    }
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49fc);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSStoreContextNoCell1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_49fc::release({
                *t_4.p() = make_unique_6a23();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Nothing_OuterContext(),
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::CreateFunctionContext(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            FUNCTION_SCOPE,
        );
        let slot_value0 = DirectHandle_HeapObject::new_String_(JSHeapBrokerTestBase::CanonicalHandle_String_(
            t as *mut JSHeapBrokerTestBase,
            Factory::InternalizeUtf8String(
                ContextSpecializationTester::factory(t),
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
            )
            .op_deref(),
        ));
        let slot_value1 = DirectHandle_HeapObject::new_String_(JSHeapBrokerTestBase::CanonicalHandle_String_(
            t as *mut JSHeapBrokerTestBase,
            Factory::InternalizeUtf8String(
                ContextSpecializationTester::factory(t),
                string_view { __data_: c"1".as_ptr(), __size_: 1 },
            )
            .op_deref(),
        ));
        let context_object0 =
            DirectHandle_Context::new_NativeContext(JSHeapBrokerTestBase::CanonicalHandle_NativeContext(
                t as *mut JSHeapBrokerTestBase,
                Factory::NewNativeContext(ContextSpecializationTester::factory(t)).op_deref(),
            ));
        let context_object1 = NewCanonicalContextForTesting(t, context_object0);
        Context::set_extension(
            context_object0.op_arrow().op_arrow().op_arrow(),
            slot_value0.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context_object1.op_arrow().op_arrow(), slot_value1.op_deref(), UPDATE_WRITE_BARRIER);
        let context0 = JSGraph::ConstantNoHole_ObjectRef(
            ContextSpecializationTester::jsgraph(t),
            MakeRef_Context(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase), context_object1).base.base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let context1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), store).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(store).Changed()"
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, store, context1, 0);
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, store, context0, 0);
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges_DirectHandle_Context(
            t,
            store,
            context_object0,
            0,
        );
    }
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2451);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSStoreContextNoCell2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    621,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                621,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                621,
            ),
            unique_ptr_2451::release({
                *t_4.p() = make_unique_b629();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_vtable {
        destroy: JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut canonical_handles = CanonicalHandles::new(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        let slot_value0 = DirectHandle_HeapObject::new_String_(CanonicalHandles::Create_String_(
            &raw mut canonical_handles,
            Factory::InternalizeUtf8String(
                TestWithNativeContext::factory(this as *const TestWithNativeContext),
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
            ),
        ));
        let slot_value1 = DirectHandle_HeapObject::new_String_(CanonicalHandles::Create_String_(
            &raw mut canonical_handles,
            Factory::InternalizeUtf8String(
                TestWithNativeContext::factory(this as *const TestWithNativeContext),
                string_view { __data_: c"1".as_ptr(), __size_: 1 },
            ),
        ));
        let context_object0 = DirectHandle_Context::new_NativeContext(CanonicalHandles::Create_NativeContext(
            &raw mut canonical_handles,
            Factory::NewNativeContext(TestWithNativeContext::factory(this as *const TestWithNativeContext)),
        ));
        let context_object1 = CanonicalHandles::Create_Context(
            &raw mut canonical_handles,
            NewContextForTesting(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), context_object0),
        );
        Context::set_extension(
            context_object0.op_arrow().op_arrow().op_arrow(),
            slot_value0.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context_object1.op_arrow().op_arrow(), slot_value1.op_deref(), UPDATE_WRITE_BARRIER);
        rt::large!(t, ContextSpecializationTester);
        ContextSpecializationTester::ctor_CanonicalHandles_ref(
            t,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            Just_OuterContext(OuterContext::new_Handle_Context(context_object1, 0)),
            &raw mut canonical_handles,
        );
        let _t = rt::guard(t);
        let start = TFGraph::NewNode(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Start(ContextSpecializationTester::common(t), 2),
        );
        TFGraph::SetStart(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::CreateFunctionContext(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            FUNCTION_SCOPE,
        );
        let context0 = TFGraph::NewNode_Node_ptr(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::Parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                0,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        rt::check!(
            !JSContextSpecialization::Reduce(ContextSpecializationTester::spec_(t), store).Changed(),
            V8_Fatal,
            c"!t.spec()->Reduce(store).Changed()"
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                1,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges(t, store, context1, 0);
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                2,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges_DirectHandle_Context(
            t,
            store,
            DirectHandle_Context::new_Context(context_object1),
            0,
        );
        let store = TFGraph::NewNode_Node_ptr_7d0a(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::StoreContextNoCell(
                ContextSpecializationTester::javascript(t),
                3,
                Context::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::CheckContextInputAndDepthChanges_DirectHandle_Context(
            t,
            store,
            context_object0,
            0,
        );
    }
}

pub static JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_test_info_() {
    *JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_354a);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceJSStoreContextNoCell3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    678,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                678,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                678,
            ),
            unique_ptr_354a::release({
                *t_4.p() = make_unique_a6b1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_ReduceJSStoreContextNoCell3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_vtable {
        destroy: JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function() { var x = 1; function inc(a) { return a + x; } return inc; })()".as_ptr(),
            0,
        );
        FunctionTester::CheckCall_f64(&raw mut T, 1.0, 0.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, 2.0, 1.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, 2.1, 1.1, 0.0);
    }
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_test_info_() {
    *JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8f67_a8f67);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpecializeJSFunction_ToConstant1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    738,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                738,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                738,
            ),
            __Cr_unique_ptr_8f67_a8f67::release({
                *t_4.p() = make_unique_5e3a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_vtable {
        destroy: JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(&raw mut T, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), c"(function() { var x = 1.5; var y = 2.25; var z = 3.75; function f(a) { return a - x + y - z; } return f; })()".as_ptr(), 0);
        FunctionTester::CheckCall_f64(&raw mut T, -3.0, 0.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, -2.0, 1.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, -1.9, 1.1, 0.0);
    }
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_test_info_() {
    *JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8229);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpecializeJSFunction_ToConstant2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    748,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                748,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                748,
            ),
            unique_ptr_8229::release({
                *t_4.p() = make_unique_4672();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_vtable {
        destroy: JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(&raw mut T, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), c"(function() { var x = -11.5; function inc() { return (function(a) { return a + x; }); } return inc(); })()".as_ptr(), 0);
        FunctionTester::CheckCall_f64(&raw mut T, -11.5, 0.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, -10.5, 1.0, 0.0);
        FunctionTester::CheckCall_f64(&raw mut T, -10.4, 1.1, 0.0);
    }
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_test_info_() {
    *JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd72);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpecializeJSFunction_ToConstant3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    758,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                758,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                758,
            ),
            unique_ptr_bd72::release({
                *t_4.p() = make_unique_99f4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test),
    pub SetUp: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test),
    pub TearDown: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test),
    pub TestBody: unsafe fn(*mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test),
    pub Setup: unsafe fn(
        *mut JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_vtable {
        destroy: JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test::dtor,
        delete: |p0| unsafe {
            JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut T = rt::room!(FunctionTester);
            FunctionTester::ctor(
                &raw mut T,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                c"(function() { if (false) { var x = 1; } function inc(a) { return x; } return inc; })()".as_ptr(),
                0,
            );
            rt::check!(
                IsUndefined(
                    FunctionTester::Call_Handle_Object_Handle_Object(
                        &raw mut T,
                        FunctionTester::NewNumber(&raw mut T, 0.0),
                        FunctionTester::NewNumber(&raw mut T, 0.0)
                    )
                    .ToHandleChecked()
                    .op_deref()
                ),
                V8_Fatal,
                c"IsUndefined( *T.Call(T.NewNumber(0.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            rt::check!(
                IsUndefined(
                    FunctionTester::Call_Handle_Object_Handle_Object(
                        &raw mut T,
                        FunctionTester::NewNumber(&raw mut T, 2.0),
                        FunctionTester::NewNumber(&raw mut T, 0.0)
                    )
                    .ToHandleChecked()
                    .op_deref()
                ),
                V8_Fatal,
                c"IsUndefined( *T.Call(T.NewNumber(2.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            rt::check!(
                IsUndefined(
                    FunctionTester::Call_Handle_Object_Handle_Object(
                        &raw mut T,
                        FunctionTester::NewNumber(&raw mut T, -2.1),
                        FunctionTester::NewNumber(&raw mut T, 0.0)
                    )
                    .ToHandleChecked()
                    .op_deref()
                ),
                V8_Fatal,
                c"IsUndefined( *T.Call(T.NewNumber(-2.1), T.NewNumber(0.0)).ToHandleChecked())"
            );
        }
        {
            let mut T = rt::room!(FunctionTester);
            FunctionTester::ctor(
                &raw mut T,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                c"(function() { if (false) { var x = 1; } function inc(a) { return a + x; } return inc; })()".as_ptr(),
                0,
            );
            rt::check!(
                IsNaN(
                    FunctionTester::Call_Handle_Object_Handle_Object(
                        &raw mut T,
                        FunctionTester::NewNumber(&raw mut T, 0.0),
                        FunctionTester::NewNumber(&raw mut T, 0.0)
                    )
                    .ToHandleChecked()
                    .op_deref()
                ),
                V8_Fatal,
                c"IsNaN(*T.Call(T.NewNumber(0.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            rt::check!(
                IsNaN(
                    FunctionTester::Call_Handle_Object_Handle_Object(
                        &raw mut T,
                        FunctionTester::NewNumber(&raw mut T, 2.0),
                        FunctionTester::NewNumber(&raw mut T, 0.0)
                    )
                    .ToHandleChecked()
                    .op_deref()
                ),
                V8_Fatal,
                c"IsNaN(*T.Call(T.NewNumber(2.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            rt::check!(
                IsNaN(
                    FunctionTester::Call_Handle_Object_Handle_Object(
                        &raw mut T,
                        FunctionTester::NewNumber(&raw mut T, -2.1),
                        FunctionTester::NewNumber(&raw mut T, 0.0)
                    )
                    .ToHandleChecked()
                    .op_deref()
                ),
                V8_Fatal,
                c"IsNaN(*T.Call(T.NewNumber(-2.1), T.NewNumber(0.0)).ToHandleChecked())"
            );
        }
    }
}

pub static JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_test_info_() {
    *JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac86);
        string::ctor_0(t_1.p(), c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpecializeJSFunction_ToConstant_uninit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    769,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                769,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                769,
            ),
            unique_ptr_ac86::release({
                *t_4.p() = make_unique_396f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTest_SpecializeJSFunction_ToConstant_uninit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}
