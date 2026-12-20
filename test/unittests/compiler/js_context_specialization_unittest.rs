// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-context-specialization-unittest.cc

use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::memory::{
    UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell0Test,
    UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell1Test,
    UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell2Test,
    UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell3Test,
    UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell0Test,
    UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell1Test,
    UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell2Test,
    UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell3Test,
    UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant1Test,
    UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant2Test,
    UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant3Test,
    UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_eq_4, cmp_eq_impl_13, cmp_eq_impl_ptr, cmp_eq_impl_tagged_tagged_2, v8_fatal,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{BranchHint, ScopeType};
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer};
use crate::src::compiler::heap_refs::ContextRef;
use crate::src::compiler::js_context_specialization::{JSContextSpecialization, OuterContext};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{JSOperatorBuilder, context_access_of};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::js_heap_broker_base::{CanonicalHandles, JSHeapBrokerTestBase};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_heap_object_heap_object, cmp_eq_impl_heap_object_object,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSpecializationTester {
    pub base: JSHeapBrokerTestBase,
    pub isolate: *mut Isolate,
    pub dependencies: CompilationDependencies,
    pub tick_counter: TickCounter,
    pub graph: *mut TFGraph,
    pub common: CommonOperatorBuilder,
    pub javascript: JSOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub jsgraph: JSGraph,
    pub reducer: GraphReducer,
    pub spec_: JSContextSpecialization,
}

impl ContextSpecializationTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSContextSpecialization::destroy(&raw mut (*this).spec_);
        GraphReducer::destroy(&raw mut (*this).reducer);
        JSGraph::destroy(&raw mut (*this).jsgraph);
        CompilationDependencies::destroy(&raw mut (*this).dependencies);
        JSHeapBrokerTestBase::destroy(this as *mut JSHeapBrokerTestBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, context: Maybe<OuterContext>) {
        JSHeapBrokerTestBase::construct(this as *mut JSHeapBrokerTestBase, isolate, zone);
        (*this).isolate = isolate;
        CompilationDependencies::construct(
            &raw mut (*this).dependencies,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            zone,
        );
        (*this).tick_counter = TickCounter::new();
        (*this).graph = Zone::make_zone::<TFGraph>(zone, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
        JSOperatorBuilder::construct(&raw mut (*this).javascript, zone);
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        SimplifiedOperatorBuilder::construct(&raw mut (*this).simplified, zone);
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            isolate,
            Self::graph(this),
            Self::common(this),
            &raw mut (*this).javascript,
            &raw mut (*this).simplified,
            &raw mut (*this).machine,
        );
        GraphReducer::construct(
            &raw mut (*this).reducer,
            zone,
            Self::graph(this),
            &raw mut (*this).tick_counter,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        (*this).spec_ = JSContextSpecialization::new(
            &raw mut (*this).reducer as *mut AdvancedReducerEditor,
            Self::jsgraph(this),
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            context,
            MaybeHandle::<JSFunction>::new(),
        );
    }

    #[inline]
    pub unsafe fn construct_with_handles(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Maybe<OuterContext>,
        handles: *mut CanonicalHandles,
    ) {
        JSHeapBrokerTestBase::construct_with_handles(this as *mut JSHeapBrokerTestBase, isolate, zone, handles);
        (*this).isolate = isolate;
        CompilationDependencies::construct(
            &raw mut (*this).dependencies,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            zone,
        );
        (*this).tick_counter = TickCounter::new();
        (*this).graph = Zone::make_zone::<TFGraph>(zone, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
        JSOperatorBuilder::construct(&raw mut (*this).javascript, zone);
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        SimplifiedOperatorBuilder::construct(&raw mut (*this).simplified, zone);
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            isolate,
            Self::graph(this),
            Self::common(this),
            &raw mut (*this).javascript,
            &raw mut (*this).simplified,
            &raw mut (*this).machine,
        );
        GraphReducer::construct(
            &raw mut (*this).reducer,
            zone,
            Self::graph(this),
            &raw mut (*this).tick_counter,
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        (*this).spec_ = JSContextSpecialization::new(
            &raw mut (*this).reducer as *mut AdvancedReducerEditor,
            Self::jsgraph(this),
            JSHeapBrokerTestBase::broker(this as *mut JSHeapBrokerTestBase),
            context,
            MaybeHandle::<JSFunction>::new(),
        );
    }

    #[inline]
    pub unsafe fn spec_(this: *mut Self) -> *mut JSContextSpecialization { &raw mut (*this).spec_ }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate) }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { &raw mut (*this).jsgraph }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { (*this).graph }
}

impl rt::Destroy for ContextSpecializationTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextSpecializationTester) { ContextSpecializationTester::destroy(this) }
}

impl ContextSpecializationTester {
    pub unsafe fn check_changes_to_value(this: *mut Self, node: *mut Node, expected_value: DirectHandle<HeapObject>) {
        let r = JSContextSpecialization::reduce(Self::spec_(this), node);
        check!(r.changed(), c"r.Changed()");
        let match_ = HeapObjectMatcher::new(r.replacement());
        check!(
            ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::has_resolved_value(
                &raw const match_.base
            ),
            c"match.HasResolvedValue()"
        );
        let _cmp = cmp_eq_impl_heap_object_heap_object(
            (*ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::resolved_value(
                &raw const match_.base,
            ))
            .deref_heap_object(),
            expected_value.deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*match.ResolvedValue() == *expected_value");
    }

    pub unsafe fn check_context_input_and_depth_changes(
        this: *mut Self,
        node: *mut Node,
        expected_new_context_object: DirectHandle<Context>,
        expected_new_depth: usize,
    ) {
        let access = *context_access_of(Node::op(node));
        let expected_control = NodeProperties::get_control_input(node, 0);
        let r = JSContextSpecialization::reduce(Self::spec_(this), node);
        check!(r.changed(), c"r.Changed()");
        let new_context = NodeProperties::get_context_input(r.replacement());
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::HeapConstant, Node::opcode(new_context));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == new_context->opcode()");
        let match_ = HeapObjectMatcher::new(new_context);
        let _cmp = cmp_eq_impl_tagged_tagged_2::<Context, Context>(
            cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(
                (*ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::resolved_value(
                    &raw const match_.base,
                ))
                .deref_heap_object(),
            ),
            expected_new_context_object.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Context>(*match.ResolvedValue()) == *expected_new_context_object");
        let _cmp = cmp_eq_impl_ptr::<Node>(NodeProperties::get_control_input(r.replacement(), 0), expected_control);
        rt::check!(_cmp, v8_fatal, c"NodeProperties::GetControlInput(r.replacement()) == expected_control");
        let new_access = *context_access_of(Node::op(r.replacement()));
        check_eq_3!(new_access.depth(), expected_new_depth, c"new_access.depth() == expected_new_depth");
        check_eq_3!(new_access.index(), access.index(), c"new_access.index() == access.index()");
        check_eq_4!(new_access.immutable(), access.immutable(), c"new_access.immutable() == access.immutable()");
    }

    pub unsafe fn check_context_input_and_depth_changes_node(
        this: *mut Self,
        node: *mut Node,
        expected_new_context: *mut Node,
        expected_new_depth: usize,
    ) {
        let access = *context_access_of(Node::op(node));
        let expected_control = NodeProperties::get_control_input(node, 0);
        let r = JSContextSpecialization::reduce(Self::spec_(this), node);
        check!(r.changed(), c"r.Changed()");
        let new_context = NodeProperties::get_context_input(r.replacement());
        let _cmp = cmp_eq_impl_ptr::<Node>(new_context, expected_new_context);
        rt::check!(_cmp, v8_fatal, c"new_context == expected_new_context");
        let _cmp = cmp_eq_impl_ptr::<Node>(NodeProperties::get_control_input(r.replacement(), 0), expected_control);
        rt::check!(_cmp, v8_fatal, c"NodeProperties::GetControlInput(r.replacement()) == expected_control");
        let new_access = *context_access_of(Node::op(r.replacement()));
        check_eq_3!(new_access.depth(), expected_new_depth, c"new_access.depth() == expected_new_depth");
        check_eq_3!(new_access.index(), access.index(), c"new_access.index() == access.index()");
        check_eq_4!(new_access.immutable(), access.immutable(), c"new_access.immutable() == access.immutable()");
    }
}

pub unsafe fn new_context_for_testing(isolate: *mut Isolate, previous: DirectHandle<Context>) -> Handle<Context> {
    let scope_info = ScopeInfo::create_for_with_scope(isolate, MaybeDirectHandle::<ScopeInfo>::new());
    let extension =
        DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(Isolate::factory(isolate)));
    Factory::new_with_context(
        Isolate::factory(isolate),
        previous,
        scope_info,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(extension),
    )
}

pub unsafe fn new_canonical_context_for_testing(
    t: *mut ContextSpecializationTester,
    previous: DirectHandle<Context>,
) -> Handle<Context> {
    let scope_info =
        DirectHandle::<ScopeInfo>::from_handle(JSHeapBrokerTestBase::canonical_handle::<Tagged<ScopeInfo>, ScopeInfo>(
            t as *mut JSHeapBrokerTestBase,
            ScopeInfo::create_for_with_scope(
                ContextSpecializationTester::isolate(t),
                MaybeDirectHandle::<ScopeInfo>::new(),
            )
            .deref(),
        ));
    let extension =
        DirectHandle::<JSObject>::from_handle(JSHeapBrokerTestBase::canonical_handle::<Tagged<JSObject>, JSObject>(
            t as *mut JSHeapBrokerTestBase,
            Factory::new_js_object_with_null_proto(Isolate::factory(ContextSpecializationTester::isolate(t))).deref(),
        ));
    JSHeapBrokerTestBase::canonical_handle::<Tagged<Context>, Context>(
        t as *mut JSHeapBrokerTestBase,
        Factory::new_with_context(
            Isolate::factory(ContextSpecializationTester::isolate(t)),
            previous,
            scope_info,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(extension),
        )
        .deref(),
    )
}

pub const SLOT_INDEX: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell0Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell0Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                nothing::<OuterContext>()
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        // Make a context and initialize it a bit for this test.
        let native = Handle::<Context>::from_handle::<NativeContext>(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<NativeContext>,
            NativeContext,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::new_native_context(ContextSpecializationTester::factory(t)).deref(),
        ));
        let subcontext1 = DirectHandle::<Context>::from_handle(new_canonical_context_for_testing(
            t,
            DirectHandle::<Context>::from_handle(native),
        ));
        let subcontext2 = new_canonical_context_for_testing(t, subcontext1);
        let expected = DirectHandle::<Object>::from_handle_string(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<String>,
            String,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::internalize_utf8_string(ContextSpecializationTester::factory(t), string_view::of(c"gboy!"))
                .deref(),
        ));
        let slot: i32 = 5;
        Context::set_no_cell(
            native.arrow().arrow(),
            slot,
            expected.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let const_context = JSGraph::constant_no_hole_object_ref(
            ContextSpecializationTester::jsgraph(t),
            make_ref_handle::<Context, ContextRef>(
                JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
                native,
            )
            .base
            .base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let deep_const_context = JSGraph::constant_no_hole_object_ref(
            ContextSpecializationTester::jsgraph(t),
            make_ref_handle::<Context, ContextRef>(
                JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
                subcontext2,
            )
            .base
            .base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let param_context = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let branch = TFGraph::new_node_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::branch(
                ContextSpecializationTester::common(t),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            param_context,
            start,
        );
        let control = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::if_true(ContextSpecializationTester::common(t)),
            branch,
        );
        // Mutable slot, constant context, depth = 0 => do nothing.
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(ContextSpecializationTester::javascript(t), 0, 0, false),
            const_context,
            start,
            control,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, non-constant context, depth = 0 => do nothing.
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(ContextSpecializationTester::javascript(t), 0, 0, false),
            param_context,
            start,
            control,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, constant context, depth > 0 => fold-in parent context.
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                ContextField::GLOBAL_EVAL_FUN_INDEX as usize,
                false,
            ),
            deep_const_context,
            start,
            control,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(r.changed(), c"r.Changed()");
        let new_context_input = NodeProperties::get_context_input(r.replacement());
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::HeapConstant, Node::opcode(new_context_input));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == new_context_input->opcode()");
        let match_ = HeapObjectMatcher::new(new_context_input);
        let _cmp = cmp_eq_impl_tagged_tagged_2::<Context, Context>(
            native.deref(),
            cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(
                (*ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::resolved_value(
                    &raw const match_.base,
                ))
                .deref_heap_object(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*native == Cast<Context>(*match.ResolvedValue())");
        let _cmp = cmp_eq_impl_ptr::<Node>(control, NodeProperties::get_control_input(r.replacement(), 0));
        rt::check!(_cmp, v8_fatal, c"control == NodeProperties::GetControlInput(r.replacement())");
        let access = *context_access_of(Node::op(r.replacement()));
        let _cmp = cmp_eq_impl_13::<ContextField, i32>(ContextField::GLOBAL_EVAL_FUN_INDEX, access.index() as i32);
        rt::check!(_cmp, v8_fatal, c"Context::GLOBAL_EVAL_FUN_INDEX == static_cast<int>(access.index())");
        check_eq!(0, access.depth() as i32, c"0 == static_cast<int>(access.depth())");
        check_eq_4!(false, access.immutable(), c"false == access.immutable()");
        // Immutable slot, constant context, depth = 0 => specialize.
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(ContextSpecializationTester::javascript(t), 0, slot as usize, true),
            const_context,
            start,
            control,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(r.changed(), c"r.Changed()");
        check!(r.replacement() != load, c"r.replacement() != load");
        let match_ = HeapObjectMatcher::new(r.replacement());
        check!(
            ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::has_resolved_value(
                &raw const match_.base
            ),
            c"match.HasResolvedValue()"
        );
        let _cmp = cmp_eq_impl_heap_object_object(
            expected.deref_object(),
            (*ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::resolved_value(
                &raw const match_.base,
            ))
            .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*expected == *match.ResolvedValue()");
        // Clean up so that verifiers don't complain.
        Context::set_no_cell(
            native.arrow().arrow(),
            slot,
            TaggedObject::from_tagged_impl(Smi::zero().base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSLoadContextNoCell0".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 166)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 166), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 166), UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell0Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSLoadContextNoCell0Test>, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell0Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell0Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell0_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL0_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell0TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell0Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell0Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell0Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell0Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell0Test),
    pub setup:
        unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL0_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSLoadContextNoCell0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell0TestVtable {
        destroy: JSContextSpecializationTestReduceJSLoadContextNoCell0Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSLoadContextNoCell0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSLoadContextNoCell0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell1Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // The graph's context chain ends in the incoming context parameter:
        //
        //   context2 <-- context1 <-- context0 (= Parameter(0))

        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                nothing::<OuterContext>()
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::create_function_context(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            ScopeType::FUNCTION_SCOPE,
        );
        let context0 = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let branch = TFGraph::new_node_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::branch(
                ContextSpecializationTester::common(t),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            context0,
            start,
        );
        let control = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::if_true(ContextSpecializationTester::common(t)),
            branch,
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load).changed(),
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load).changed(),
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context1, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context1, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context0, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context0, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context0, 1);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context0, 1);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_load_context_no_cell1_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSLoadContextNoCell1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 244)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 244), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 244), UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSLoadContextNoCell1Test>, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell1Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell1Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell1_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell1TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell1Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell1Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell1Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell1Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell1Test),
    pub setup:
        unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSLoadContextNoCell1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell1TestVtable {
        destroy: JSContextSpecializationTestReduceJSLoadContextNoCell1Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSLoadContextNoCell1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSLoadContextNoCell1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell2Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // The graph's context chain ends in a constant context (context_object1),
        // which has another outer context (context_object0).
        //
        //   context2 <-- context1 <-- context0 (=
        //   heap_constant_no_hole(context_object1))
        //   context_object1 <~~ context_object0

        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                nothing::<OuterContext>()
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::create_function_context(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            ScopeType::FUNCTION_SCOPE,
        );
        let slot_value0 = DirectHandle::<HeapObject>::from_handle_string(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<String>,
            String,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::internalize_utf8_string(ContextSpecializationTester::factory(t), string_view::of(c"0")).deref(),
        ));
        let slot_value1 = DirectHandle::<HeapObject>::from_handle_string(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<String>,
            String,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::internalize_utf8_string(ContextSpecializationTester::factory(t), string_view::of(c"1")).deref(),
        ));
        let context_object0 =
            DirectHandle::<Context>::from_handle_native_context(JSHeapBrokerTestBase::canonical_handle::<
                Tagged<NativeContext>,
                NativeContext,
            >(
                t as *mut JSHeapBrokerTestBase,
                Factory::new_native_context(ContextSpecializationTester::factory(t)).deref(),
            ));
        let context_object1 = new_canonical_context_for_testing(t, context_object0);
        Context::set_extension(
            context_object0.arrow().arrow().arrow(),
            slot_value0.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(
            context_object1.arrow().arrow(),
            slot_value1.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let context0 = JSGraph::constant_no_hole_object_ref(
            ContextSpecializationTester::jsgraph(t),
            make_ref_handle::<Context, ContextRef>(
                JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
                context_object1,
            )
            .base
            .base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let context1 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let param = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let branch = TFGraph::new_node_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::branch(
                ContextSpecializationTester::common(t),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            param,
            start,
        );
        let control = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::if_true(ContextSpecializationTester::common(t)),
            branch,
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load).changed(),
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load).changed(),
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context1, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context1, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context0, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                ContextField::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_changes_to_value(t, load, slot_value1);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes(t, load, context_object0, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                ContextField::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_changes_to_value(t, load, slot_value0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_load_context_no_cell2_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSLoadContextNoCell2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 322)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 322), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 322), UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSLoadContextNoCell2Test>, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell2Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell2Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell2_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell2TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell2Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell2Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell2Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell2Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell2Test),
    pub setup:
        unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSLoadContextNoCell2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell2TestVtable {
        destroy: JSContextSpecializationTestReduceJSLoadContextNoCell2Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSLoadContextNoCell2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSLoadContextNoCell2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell3Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell3Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Like in ReduceJSLoadContextNoCell1, the graph's context chain ends in the
        // incoming context parameter.  However, this time we provide a concrete
        // context for this parameter as the "specialization context".  We choose
        // context_object2 from ReduceJSLoadContextNoCell2 for this, so almost all
        // test expectations are the same as in ReduceJSLoadContextNoCell2.

        let slot_value0 = DirectHandle::<HeapObject>::from_handle_string(Factory::internalize_utf8_string(
            TestWithNativeContext::factory(this as *const TestWithNativeContext),
            string_view::of(c"0"),
        ));
        let slot_value1 = DirectHandle::<HeapObject>::from_handle_string(Factory::internalize_utf8_string(
            TestWithNativeContext::factory(this as *const TestWithNativeContext),
            string_view::of(c"1"),
        ));
        rt::scoped!(
            CanonicalHandles,
            canonical_handles = CanonicalHandles::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
            )
        );
        let context_object0 =
            DirectHandle::<Context>::from_handle_native_context(CanonicalHandles::create_handle::<NativeContext>(
                &raw mut canonical_handles,
                Factory::new_native_context(TestWithNativeContext::factory(this as *const TestWithNativeContext)),
            ));
        let context_object1 = CanonicalHandles::create_handle::<Context>(
            &raw mut canonical_handles,
            new_context_for_testing(TestWithIsolate::i_isolate(this as *const TestWithIsolate), context_object0),
        );
        Context::set_extension(
            context_object0.arrow().arrow().arrow(),
            slot_value0.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(
            context_object1.arrow().arrow(),
            slot_value1.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::object!(
            t = ContextSpecializationTester::construct_with_handles(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                just::<OuterContext>(OuterContext::with_context(context_object1, 0)),
                &raw mut canonical_handles
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 2),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::create_function_context(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            ScopeType::FUNCTION_SCOPE,
        );
        let context0 = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let branch = TFGraph::new_node_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::branch(
                ContextSpecializationTester::common(t),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            context0,
            start,
        );
        let control = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::if_true(ContextSpecializationTester::common(t)),
            branch,
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load).changed(),
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load).changed(),
            c"!t.spec()->Reduce(load).Changed()"
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context1, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, load, context1, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes(
            t,
            load,
            DirectHandle::<Context>::from_handle(context_object1),
            0,
        );
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                ContextField::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_changes_to_value(t, load, slot_value1);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                SLOT_INDEX as usize,
                false,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes(t, load, context_object0, 0);
        let load = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::load_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                ContextField::EXTENSION_INDEX as usize,
                true,
            ),
            context2,
            start,
            control,
        );
        ContextSpecializationTester::check_changes_to_value(t, load, slot_value0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_load_context_no_cell3_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSLoadContextNoCell3".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 417)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 417), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 417), UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell3Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSLoadContextNoCell3Test>, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell3Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell3Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell3_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell3TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell3Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell3Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell3Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell3Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell3Test),
    pub setup:
        unsafe fn(*mut JSContextSpecializationTestReduceJSLoadContextNoCell3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSLoadContextNoCell3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell3TestVtable {
        destroy: JSContextSpecializationTestReduceJSLoadContextNoCell3Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSLoadContextNoCell3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSLoadContextNoCell3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell0Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell0Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                nothing::<OuterContext>()
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        // Make a context and initialize it a bit for this test.
        let native = Handle::<Context>::from_handle::<NativeContext>(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<NativeContext>,
            NativeContext,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::new_native_context(ContextSpecializationTester::factory(t)).deref(),
        ));
        let subcontext1 = DirectHandle::<Context>::from_handle(new_canonical_context_for_testing(
            t,
            DirectHandle::<Context>::from_handle(native),
        ));
        let subcontext2 = new_canonical_context_for_testing(t, subcontext1);
        let expected = DirectHandle::<Object>::from_handle_string(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<String>,
            String,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::internalize_utf8_string(ContextSpecializationTester::factory(t), string_view::of(c"gboy!"))
                .deref(),
        ));
        let slot: i32 = 5;
        Context::set_no_cell(
            native.arrow().arrow(),
            slot,
            expected.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let const_context = JSGraph::constant_no_hole_object_ref(
            ContextSpecializationTester::jsgraph(t),
            make_ref_handle::<Context, ContextRef>(
                JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
                native,
            )
            .base
            .base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let deep_const_context = JSGraph::constant_no_hole_object_ref(
            ContextSpecializationTester::jsgraph(t),
            make_ref_handle::<Context, ContextRef>(
                JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
                subcontext2,
            )
            .base
            .base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let param_context = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        // Mutable slot, constant context, depth = 0 => do nothing.
        let load = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(ContextSpecializationTester::javascript(t), 0, 0),
            const_context,
            const_context,
            start,
            start,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, non-constant context, depth = 0 => do nothing.
        let load = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(ContextSpecializationTester::javascript(t), 0, 0),
            param_context,
            param_context,
            start,
            start,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(!r.changed(), c"!r.Changed()");
        // Immutable slot, constant context, depth = 0 => do nothing.
        let load = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(ContextSpecializationTester::javascript(t), 0, slot as usize),
            const_context,
            const_context,
            start,
            start,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, constant context, depth > 0 => fold-in parent context.
        let load = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                ContextField::GLOBAL_EVAL_FUN_INDEX as usize,
            ),
            deep_const_context,
            deep_const_context,
            start,
            start,
        );
        let r = JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), load);
        check!(r.changed(), c"r.Changed()");
        let new_context_input = NodeProperties::get_context_input(r.replacement());
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::HeapConstant, Node::opcode(new_context_input));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == new_context_input->opcode()");
        let match_ = HeapObjectMatcher::new(new_context_input);
        let _cmp = cmp_eq_impl_tagged_tagged_2::<Context, Context>(
            native.deref(),
            cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(
                (*ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::resolved_value(
                    &raw const match_.base,
                ))
                .deref_heap_object(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*native == Cast<Context>(*match.ResolvedValue())");
        let access = *context_access_of(Node::op(r.replacement()));
        let _cmp = cmp_eq_impl_13::<ContextField, i32>(ContextField::GLOBAL_EVAL_FUN_INDEX, access.index() as i32);
        rt::check!(_cmp, v8_fatal, c"Context::GLOBAL_EVAL_FUN_INDEX == static_cast<int>(access.index())");
        check_eq!(0, access.depth() as i32, c"0 == static_cast<int>(access.depth())");
        check_eq_4!(false, access.immutable(), c"false == access.immutable()");
        // Clean up so that verifiers don't complain.
        Context::set_no_cell(
            native.arrow().arrow(),
            slot,
            TaggedObject::from_tagged_impl(Smi::zero().base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell0_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSStoreContextNoCell0".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 511)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 511), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 511), UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell0Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSStoreContextNoCell0Test>, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell0Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell0Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell0_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell0TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell0Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell0Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell0Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell0Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell0Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestReduceJSStoreContextNoCell0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSStoreContextNoCell0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell0TestVtable {
        destroy: JSContextSpecializationTestReduceJSStoreContextNoCell0Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSStoreContextNoCell0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSStoreContextNoCell0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell1Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                nothing::<OuterContext>()
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::create_function_context(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            ScopeType::FUNCTION_SCOPE,
        );
        let context0 = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                SLOT_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), store).changed(),
            c"!t.spec()->Reduce(store).Changed()"
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                SLOT_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, store, context1, 0);
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                SLOT_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, store, context0, 0);
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                SLOT_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, store, context0, 1);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell1_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSStoreContextNoCell1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 577)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 577), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 577), UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSStoreContextNoCell1Test>, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell1Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell1Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell1_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell1TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell1Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell1Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell1Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell1Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell1Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestReduceJSStoreContextNoCell1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSStoreContextNoCell1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell1TestVtable {
        destroy: JSContextSpecializationTestReduceJSStoreContextNoCell1Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSStoreContextNoCell1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSStoreContextNoCell1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell2Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                nothing::<OuterContext>()
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 0),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::create_function_context(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            ScopeType::FUNCTION_SCOPE,
        );
        let slot_value0 = DirectHandle::<HeapObject>::from_handle_string(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<String>,
            String,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::internalize_utf8_string(ContextSpecializationTester::factory(t), string_view::of(c"0")).deref(),
        ));
        let slot_value1 = DirectHandle::<HeapObject>::from_handle_string(JSHeapBrokerTestBase::canonical_handle::<
            Tagged<String>,
            String,
        >(
            t as *mut JSHeapBrokerTestBase,
            Factory::internalize_utf8_string(ContextSpecializationTester::factory(t), string_view::of(c"1")).deref(),
        ));
        let context_object0 =
            DirectHandle::<Context>::from_handle_native_context(JSHeapBrokerTestBase::canonical_handle::<
                Tagged<NativeContext>,
                NativeContext,
            >(
                t as *mut JSHeapBrokerTestBase,
                Factory::new_native_context(ContextSpecializationTester::factory(t)).deref(),
            ));
        let context_object1 = new_canonical_context_for_testing(t, context_object0);
        Context::set_extension(
            context_object0.arrow().arrow().arrow(),
            slot_value0.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(
            context_object1.arrow().arrow(),
            slot_value1.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let context0 = JSGraph::constant_no_hole_object_ref(
            ContextSpecializationTester::jsgraph(t),
            make_ref_handle::<Context, ContextRef>(
                JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
                context_object1,
            )
            .base
            .base,
            JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase),
        );
        let context1 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), store).changed(),
            c"!t.spec()->Reduce(store).Changed()"
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, store, context1, 0);
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, store, context0, 0);
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes(t, store, context_object0, 0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell2_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSStoreContextNoCell2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 621)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 621), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 621), UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSStoreContextNoCell2Test>, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell2Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell2Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell2_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell2TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell2Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell2Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell2Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell2Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell2Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestReduceJSStoreContextNoCell2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSStoreContextNoCell2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell2TestVtable {
        destroy: JSContextSpecializationTestReduceJSStoreContextNoCell2Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSStoreContextNoCell2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSStoreContextNoCell2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell3Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell3Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            CanonicalHandles,
            canonical_handles = CanonicalHandles::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
            )
        );
        let slot_value0 = DirectHandle::<HeapObject>::from_handle_string(CanonicalHandles::create_handle::<String>(
            &raw mut canonical_handles,
            Factory::internalize_utf8_string(
                TestWithNativeContext::factory(this as *const TestWithNativeContext),
                string_view::of(c"0"),
            ),
        ));
        let slot_value1 = DirectHandle::<HeapObject>::from_handle_string(CanonicalHandles::create_handle::<String>(
            &raw mut canonical_handles,
            Factory::internalize_utf8_string(
                TestWithNativeContext::factory(this as *const TestWithNativeContext),
                string_view::of(c"1"),
            ),
        ));
        let context_object0 =
            DirectHandle::<Context>::from_handle_native_context(CanonicalHandles::create_handle::<NativeContext>(
                &raw mut canonical_handles,
                Factory::new_native_context(TestWithNativeContext::factory(this as *const TestWithNativeContext)),
            ));
        let context_object1 = CanonicalHandles::create_handle::<Context>(
            &raw mut canonical_handles,
            new_context_for_testing(TestWithIsolate::i_isolate(this as *const TestWithIsolate), context_object0),
        );
        Context::set_extension(
            context_object0.arrow().arrow().arrow(),
            slot_value0.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(
            context_object1.arrow().arrow(),
            slot_value1.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::object!(
            t = ContextSpecializationTester::construct_with_handles(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                just::<OuterContext>(OuterContext::with_context(context_object1, 0)),
                &raw mut canonical_handles
            )
        );
        let start = TFGraph::new_node_2(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::start(ContextSpecializationTester::common(t), 2),
        );
        TFGraph::set_start(ContextSpecializationTester::graph(t), start);
        let empty = JSHeapBroker::empty_scope_info(JSHeapBrokerTestBase::broker(t as *mut JSHeapBrokerTestBase));
        let create_function_context = JSOperatorBuilder::create_function_context(
            ContextSpecializationTester::javascript(t),
            empty,
            42,
            ScopeType::FUNCTION_SCOPE,
        );
        let context0 = TFGraph::new_node_operator_node(
            ContextSpecializationTester::graph(t),
            CommonOperatorBuilder::parameter(ContextSpecializationTester::common(t), 0, std::ptr::null::<i8>()),
            start,
        );
        let context1 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context0,
            start,
            start,
        );
        let context2 = TFGraph::new_node_node_node_operator_3(
            ContextSpecializationTester::graph(t),
            create_function_context,
            context1,
            start,
            start,
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                0,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        check!(
            !JSContextSpecialization::reduce(ContextSpecializationTester::spec_(t), store).changed(),
            c"!t.spec()->Reduce(store).Changed()"
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                1,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes_node(t, store, context1, 0);
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                2,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes(
            t,
            store,
            DirectHandle::<Context>::from_handle(context_object1),
            0,
        );
        let store = TFGraph::new_node_node_node_node_16(
            ContextSpecializationTester::graph(t),
            JSOperatorBuilder::store_context_no_cell(
                ContextSpecializationTester::javascript(t),
                3,
                ContextField::EXTENSION_INDEX as usize,
            ),
            context2,
            context2,
            start,
            start,
        );
        ContextSpecializationTester::check_context_input_and_depth_changes(t, store, context_object0, 0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell3_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReduceJSStoreContextNoCell3".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 678)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 678), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 678), UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell3Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestReduceJSStoreContextNoCell3Test>, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell3Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell3Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell3_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell3TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell3Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell3Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell3Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell3Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestReduceJSStoreContextNoCell3Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestReduceJSStoreContextNoCell3Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestReduceJSStoreContextNoCell3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell3TestVtable {
        destroy: JSContextSpecializationTestReduceJSStoreContextNoCell3Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestReduceJSStoreContextNoCell3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestReduceJSStoreContextNoCell3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant1Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function() { var x = 1; function inc(a) { return a + x; } return inc; })()".as_ptr(),
                0
            )
        );
        FunctionTester::check_call_f64(t, 1.0, 0.0, 0.0);
        FunctionTester::check_call_f64(t, 2.0, 1.0, 0.0);
        FunctionTester::check_call_f64(t, 2.1, 1.1, 0.0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant1_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SpecializeJSFunction_ToConstant1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                738,
            ))
            .0,
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                738,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                738,
            ),
            UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant1Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<JSContextSpecializationTestSpecializeJSFunctionToConstant1Test>,
                        UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant1Test,
                    >(TestFactoryImpl::<
                        JSContextSpecializationTestSpecializeJSFunctionToConstant1Test,
                    >::new_js_context_specialization_test_specialize_js_function_to_constant1_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant1TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant1Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant1Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant1Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant1Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant1Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestSpecializeJSFunctionToConstant1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestSpecializeJSFunctionToConstant1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstant1TestVtable {
        destroy: JSContextSpecializationTestSpecializeJSFunctionToConstant1Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestSpecializeJSFunctionToConstant1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestSpecializeJSFunctionToConstant1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant2Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), c"(function() { var x = 1.5; var y = 2.25; var z = 3.75; function f(a) { return a - x + y - z; } return f; })()".as_ptr(), 0));
        FunctionTester::check_call_f64(t, -3.0, 0.0, 0.0);
        FunctionTester::check_call_f64(t, -2.0, 1.0, 0.0);
        FunctionTester::check_call_f64(t, -1.9, 1.1, 0.0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant2_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SpecializeJSFunction_ToConstant2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                748,
            ))
            .0,
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                748,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                748,
            ),
            UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant2Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<JSContextSpecializationTestSpecializeJSFunctionToConstant2Test>,
                        UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant2Test,
                    >(TestFactoryImpl::<
                        JSContextSpecializationTestSpecializeJSFunctionToConstant2Test,
                    >::new_js_context_specialization_test_specialize_js_function_to_constant2_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant2TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant2Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant2Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant2Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant2Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant2Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestSpecializeJSFunctionToConstant2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestSpecializeJSFunctionToConstant2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstant2TestVtable {
        destroy: JSContextSpecializationTestSpecializeJSFunctionToConstant2Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestSpecializeJSFunctionToConstant2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestSpecializeJSFunctionToConstant2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant3Test {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant3Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), c"(function() { var x = -11.5; function inc() { return (function(a) { return a + x; }); } return inc(); })()".as_ptr(), 0));
        FunctionTester::check_call_f64(t, -11.5, 0.0, 0.0);
        FunctionTester::check_call_f64(t, -10.5, 1.0, 0.0);
        FunctionTester::check_call_f64(t, -10.4, 1.1, 0.0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant3_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SpecializeJSFunction_ToConstant3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                758,
            ))
            .0,
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                758,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(),
                758,
            ),
            UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant3Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<JSContextSpecializationTestSpecializeJSFunctionToConstant3Test>,
                        UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant3Test,
                    >(TestFactoryImpl::<
                        JSContextSpecializationTestSpecializeJSFunctionToConstant3Test,
                    >::new_js_context_specialization_test_specialize_js_function_to_constant3_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant3TestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant3Test),
    pub delete: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant3Test),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant3Test),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant3Test),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstant3Test),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestSpecializeJSFunctionToConstant3Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestSpecializeJSFunctionToConstant3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstant3TestVtable {
        destroy: JSContextSpecializationTestSpecializeJSFunctionToConstant3Test::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestSpecializeJSFunctionToConstant3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestSpecializeJSFunctionToConstant3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest {
    pub base: TestWithNativeContextAndZone,
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::local!(
                t = FunctionTester::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    c"(function() { if (false) { var x = 1; } function inc(a) { return x; } return inc; })()".as_ptr(),
                    0
                )
            ); // x is undefined!
            check!(
                is_undefined_object(
                    FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(
                        t,
                        FunctionTester::new_number(t, 0.0),
                        FunctionTester::new_number(t, 0.0)
                    )
                    .to_handle_checked()
                    .deref_object()
                ),
                c"IsUndefined( *T.Call(T.NewNumber(0.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            check!(
                is_undefined_object(
                    FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(
                        t,
                        FunctionTester::new_number(t, 2.0),
                        FunctionTester::new_number(t, 0.0)
                    )
                    .to_handle_checked()
                    .deref_object()
                ),
                c"IsUndefined( *T.Call(T.NewNumber(2.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            check!(
                is_undefined_object(
                    FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(
                        t,
                        FunctionTester::new_number(t, -2.1),
                        FunctionTester::new_number(t, 0.0)
                    )
                    .to_handle_checked()
                    .deref_object()
                ),
                c"IsUndefined( *T.Call(T.NewNumber(-2.1), T.NewNumber(0.0)).ToHandleChecked())"
            );
        }
        {
            rt::local!(
                t = FunctionTester::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    c"(function() { if (false) { var x = 1; } function inc(a) { return a + x; } return inc; })()"
                        .as_ptr(),
                    0
                )
            ); // x is undefined!
            check!(
                is_nan(
                    FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(
                        t,
                        FunctionTester::new_number(t, 0.0),
                        FunctionTester::new_number(t, 0.0)
                    )
                    .to_handle_checked()
                    .deref_object()
                ),
                c"IsNaN(*T.Call(T.NewNumber(0.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            check!(
                is_nan(
                    FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(
                        t,
                        FunctionTester::new_number(t, 2.0),
                        FunctionTester::new_number(t, 0.0)
                    )
                    .to_handle_checked()
                    .deref_object()
                ),
                c"IsNaN(*T.Call(T.NewNumber(2.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            check!(
                is_nan(
                    FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(
                        t,
                        FunctionTester::new_number(t, -2.1),
                        FunctionTester::new_number(t, 0.0)
                    )
                    .to_handle_checked()
                    .deref_object()
                ),
                c"IsNaN(*T.Call(T.NewNumber(-2.1), T.NewNumber(0.0)).ToHandleChecked())"
            );
        }
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant_uninit_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JSContextSpecializationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SpecializeJSFunction_ToConstant_uninit".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 769)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 769), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".as_ptr(), 769), UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest>, UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest>(TestFactoryImpl::<JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest>::new_js_context_specialization_test_specialize_js_function_to_constant_uninit_test())).0) as *mut TestFactoryBase)
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTestVtable {
    pub destroy: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest),
    pub delete: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest),
    pub set_up: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest),
    pub tear_down: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest),
    pub test_body: unsafe fn(*mut JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest),
    pub setup: unsafe fn(
        *mut JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTestVtable {
        destroy: JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest::destroy,
        delete: |p0| unsafe {
            JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
