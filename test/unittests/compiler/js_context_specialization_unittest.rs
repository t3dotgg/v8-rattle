// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-context-specialization-unittest.cc

use std::ptr;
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
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_10, cmp_eq_impl_tagged_tagged, v8_fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{BranchHint, ScopeType};
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::graph_reducer::GraphReducer;
use crate::src::compiler::heap_refs::ContextRef;
use crate::src::compiler::js_context_specialization::{JSContextSpecialization, OuterContext};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::make_ref_handle;
use crate::src::compiler::js_operator::{JSOperatorBuilder, context_access_of};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_nan};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSpecializationTester {
    pub base: JSHeapBrokerTestBase,
    pub isolate: Ptr<Isolate>,
    pub dependencies: CompilationDependencies,
    pub tick_counter: TickCounter,
    pub graph: Ptr<TFGraph>,
    pub common: CommonOperatorBuilder,
    pub javascript: JSOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub jsgraph: JSGraph,
    pub reducer: GraphReducer,
    pub spec_: JSContextSpecialization,
}

rt::derives!(ContextSpecializationTester, base: JSHeapBrokerTestBase);

impl ContextSpecializationTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.spec_.destroy();
        self.reducer.destroy();
        self.jsgraph.destroy();
        self.dependencies.destroy();
        JSHeapBrokerTestBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Maybe<OuterContext>) {
        JSHeapBrokerTestBase::construct(self, isolate, zone);
        self.m().isolate = isolate;
        self.dependencies.construct(self.broker(), zone);
        self.m().tick_counter = TickCounter::new();
        self.m().graph = zone.make_tf_graph(zone);
        self.common.construct(zone);
        self.javascript.construct(zone);
        self.machine.construct(
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.simplified.construct(zone);
        self.jsgraph.construct(
            isolate,
            self.graph(),
            self.common(),
            self.javascript.p(),
            self.simplified.p(),
            self.machine.p(),
        );
        self.reducer.construct(zone, self.graph(), self.tick_counter.p(), self.broker(), Ptr::null(), Ptr::null());
        self.m().spec_ = JSContextSpecialization::new(
            self.reducer.p().cast(),
            self.jsgraph(),
            self.broker(),
            context,
            MaybeHandle::new(),
        );
    }

    #[inline]
    pub unsafe fn construct_with_handles(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Maybe<OuterContext>,
        handles: Ptr<CanonicalHandles>,
    ) {
        JSHeapBrokerTestBase::construct_with_handles(self, isolate, zone, handles);
        self.m().isolate = isolate;
        self.dependencies.construct(self.broker(), zone);
        self.m().tick_counter = TickCounter::new();
        self.m().graph = zone.make_tf_graph(zone);
        self.common.construct(zone);
        self.javascript.construct(zone);
        self.machine.construct(
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.simplified.construct(zone);
        self.jsgraph.construct(
            isolate,
            self.graph(),
            self.common(),
            self.javascript.p(),
            self.simplified.p(),
            self.machine.p(),
        );
        self.reducer.construct(zone, self.graph(), self.tick_counter.p(), self.broker(), Ptr::null(), Ptr::null());
        self.m().spec_ = JSContextSpecialization::new(
            self.reducer.p().cast(),
            self.jsgraph(),
            self.broker(),
            context,
            MaybeHandle::new(),
        );
    }

    #[inline]
    pub unsafe fn spec_(&self) -> Ptr<JSContextSpecialization> { self.spec_.p() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common.p() }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.javascript.p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph.p() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }
}

impl rt::Destroy for ContextSpecializationTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextSpecializationTester) { ContextSpecializationTester::destroy(&*this) }
}

impl ContextSpecializationTester {
    pub unsafe fn check_changes_to_value(&self, node: Ptr<Node>, expected_value: DirectHandle<HeapObject>) {
        let r = self.spec_().reduce(node);
        check!(r.changed(), c"r.Changed()");
        let match_ = HeapObjectMatcher::new(r.replacement());
        check!(match_.has_resolved_value(), c"match.HasResolvedValue()");
        let _cmp = cmp_eq_impl_heap_object_heap_object(
            (*match_.resolved_value()).deref_heap_object(),
            expected_value.deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*match.ResolvedValue() == *expected_value");
    }

    pub unsafe fn check_context_input_and_depth_changes(
        &self,
        node: Ptr<Node>,
        expected_new_context_object: DirectHandle<Context>,
        expected_new_depth: usize,
    ) {
        let access = *context_access_of(node.op());
        let expected_control = NodeProperties::get_control_input(node, 0);
        let r = self.spec_().reduce(node);
        check!(r.changed(), c"r.Changed()");
        let new_context = NodeProperties::get_context_input(r.replacement());
        let _cmp = matches!(new_context.opcode(), IrOpcodeValue::HeapConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == new_context->opcode()");
        let match_ = HeapObjectMatcher::new(new_context);
        let _cmp = cmp_eq_impl_tagged_tagged(
            cast::<Context, HeapObject, _, Tagged<Context>>((*match_.resolved_value()).deref_heap_object()),
            expected_new_context_object.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<Context>(*match.ResolvedValue()) == *expected_new_context_object");
        check_eq!(
            NodeProperties::get_control_input(r.replacement(), 0),
            expected_control,
            c"NodeProperties::GetControlInput(r.replacement()) == expected_control"
        );
        let new_access = *context_access_of(r.replacement().op());
        check_eq!(new_access.depth(), expected_new_depth, c"new_access.depth() == expected_new_depth");
        check_eq!(new_access.index(), access.index(), c"new_access.index() == access.index()");
        check_eq!(new_access.immutable(), access.immutable(), c"new_access.immutable() == access.immutable()");
    }

    pub unsafe fn check_context_input_and_depth_changes_node(
        &self,
        node: Ptr<Node>,
        expected_new_context: Ptr<Node>,
        expected_new_depth: usize,
    ) {
        let access = *context_access_of(node.op());
        let expected_control = NodeProperties::get_control_input(node, 0);
        let r = self.spec_().reduce(node);
        check!(r.changed(), c"r.Changed()");
        let new_context = NodeProperties::get_context_input(r.replacement());
        check_eq!(new_context, expected_new_context, c"new_context == expected_new_context");
        check_eq!(
            NodeProperties::get_control_input(r.replacement(), 0),
            expected_control,
            c"NodeProperties::GetControlInput(r.replacement()) == expected_control"
        );
        let new_access = *context_access_of(r.replacement().op());
        check_eq!(new_access.depth(), expected_new_depth, c"new_access.depth() == expected_new_depth");
        check_eq!(new_access.index(), access.index(), c"new_access.index() == access.index()");
        check_eq!(new_access.immutable(), access.immutable(), c"new_access.immutable() == access.immutable()");
    }
}

pub unsafe fn new_context_for_testing(isolate: Ptr<Isolate>, previous: DirectHandle<Context>) -> Handle_2<Context> {
    let scope_info = ScopeInfo::create_for_with_scope(isolate, MaybeDirectHandle::new());
    let extension = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_with_null_proto());
    isolate.factory().new_with_context(previous, scope_info, DirectHandle::from_direct_handle_js_object(extension))
}

pub unsafe fn new_canonical_context_for_testing(
    t: Ptr<ContextSpecializationTester>,
    previous: DirectHandle<Context>,
) -> Handle_2<Context> {
    let scope_info = <DirectHandle<ScopeInfo>>::from_handle(
        t.canonical_handle::<ScopeInfo, Tagged<ScopeInfo>, Handle_2<ScopeInfo>>(
            ScopeInfo::create_for_with_scope(t.isolate(), MaybeDirectHandle::new()).deref(),
        ),
    );
    let extension =
        <DirectHandle<JSObject>>::from_handle(t.canonical_handle::<JSObject, Tagged<JSObject>, Handle_2<JSObject>>(
            t.isolate().factory().new_js_object_with_null_proto().deref(),
        ));
    t.canonical_handle::<Context, Tagged<Context>, Handle_2<Context>>(
        t.isolate()
            .factory()
            .new_with_context(previous, scope_info, DirectHandle::from_direct_handle_js_object(extension))
            .deref(),
    )
}

pub const SLOT_INDEX: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell0Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSLoadContextNoCell0Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSLoadContextNoCell0Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                nothing::<OuterContext>()
            )
        );
        let start = t.graph().new_node_2(t.common().start(0));
        t.graph().set_start(start);
        // Make a context and initialize it a bit for this test.
        let native = Handle_2::<Context>::from_handle(
            t.canonical_handle::<NativeContext, Tagged<NativeContext>, Handle_2<NativeContext>>(
                t.factory().new_native_context().deref(),
            ),
        );
        let subcontext1 = <DirectHandle<Context>>::from_handle(new_canonical_context_for_testing(
            t,
            DirectHandle::from_handle(native),
        ));
        let subcontext2 = new_canonical_context_for_testing(t, subcontext1);
        let expected = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            t.canonical_handle::<String, Tagged<String>, Handle_2<String>>(
                t.factory().internalize_utf8_string(string_view::of(c"gboy!")).deref(),
            ),
        );
        let slot: i32 = 5;
        native.set_no_cell(slot, expected.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let const_context = t
            .jsgraph()
            .constant_no_hole_object_ref(make_ref_handle::<_, ContextRef>(t.broker(), native).base.base, t.broker());
        let deep_const_context = t.jsgraph().constant_no_hole_object_ref(
            make_ref_handle::<_, ContextRef>(t.broker(), subcontext2).base.base,
            t.broker(),
        );
        let param_context = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        let branch = t.graph().new_node_with_2_nodes(
            t.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            param_context,
            start,
        );
        let control = t.graph().new_node_with_node(t.common().if_true(), branch);
        // Mutable slot, constant context, depth = 0 => do nothing.
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, 0, false),
            const_context,
            start,
            control,
        );
        let r = t.spec_().reduce(load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, non-constant context, depth = 0 => do nothing.
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, 0, false),
            param_context,
            start,
            control,
        );
        let r = t.spec_().reduce(load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, constant context, depth > 0 => fold-in parent context.
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, ContextField::GLOBAL_EVAL_FUN_INDEX as usize, false),
            deep_const_context,
            start,
            control,
        );
        let r = t.spec_().reduce(load);
        check!(r.changed(), c"r.Changed()");
        let new_context_input = NodeProperties::get_context_input(r.replacement());
        let _cmp = matches!(new_context_input.opcode(), IrOpcodeValue::HeapConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == new_context_input->opcode()");
        let match_ = HeapObjectMatcher::new(new_context_input);
        let _cmp = cmp_eq_impl_tagged_tagged(
            native.deref(),
            cast::<Context, HeapObject, _, Tagged<Context>>((*match_.resolved_value()).deref_heap_object()),
        );
        rt::check!(_cmp, v8_fatal, c"*native == Cast<Context>(*match.ResolvedValue())");
        check_eq!(
            control,
            NodeProperties::get_control_input(r.replacement(), 0),
            c"control == NodeProperties::GetControlInput(r.replacement())"
        );
        let access = *context_access_of(r.replacement().op());
        let _cmp = cmp_eq_impl_10(ContextField::GLOBAL_EVAL_FUN_INDEX, access.index() as i32);
        rt::check!(_cmp, v8_fatal, c"Context::GLOBAL_EVAL_FUN_INDEX == static_cast<int>(access.index())");
        check_eq!(0, access.depth() as i32, c"0 == static_cast<int>(access.depth())");
        check_eq!(false, access.immutable(), c"false == access.immutable()");
        // Immutable slot, constant context, depth = 0 => specialize.
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, slot as usize, true),
            const_context,
            start,
            control,
        );
        let r = t.spec_().reduce(load);
        check!(r.changed(), c"r.Changed()");
        check!(r.replacement() != load, c"r.replacement() != load");
        let match_ = HeapObjectMatcher::new(r.replacement());
        check!(match_.has_resolved_value(), c"match.HasResolvedValue()");
        let _cmp =
            cmp_eq_impl_heap_object_object(expected.deref_object(), (*match_.resolved_value()).deref_heap_object());
        rt::check!(_cmp, v8_fatal, c"*expected == *match.ResolvedValue()");
        // Clean up so that verifiers don't complain.
        native.set_no_cell(
            slot,
            TaggedObject::from_tagged_impl(Smi::zero().base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSLoadContextNoCell0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 166), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell0Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell0Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell0_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell0TestVtable {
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
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSLoadContextNoCell1Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSLoadContextNoCell1Test {
    pub unsafe fn test_body(&self) {
        // The graph's context chain ends in the incoming context parameter:
        //
        //   context2 <-- context1 <-- context0 (= Parameter(0))

        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                nothing::<OuterContext>()
            )
        );
        let start = t.graph().new_node_2(t.common().start(0));
        t.graph().set_start(start);
        let empty = t.broker().empty_scope_info();
        let create_function_context = t.javascript().create_function_context(empty, 42, ScopeType::FUNCTION_SCOPE);
        let context0 = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        let context1 = t.graph().new_node_with_3_nodes(create_function_context, context0, start, start);
        let context2 = t.graph().new_node_with_3_nodes(create_function_context, context1, start, start);
        let branch = t.graph().new_node_with_2_nodes(
            t.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            context0,
            start,
        );
        let control = t.graph().new_node_with_node(t.common().if_true(), branch);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        check!(!t.spec_().reduce(load).changed(), c"!t.spec()->Reduce(load).Changed()");
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        check!(!t.spec_().reduce(load).changed(), c"!t.spec()->Reduce(load).Changed()");
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(1, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context1, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(1, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context1, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context0, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context0, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(3, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context0, 1);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(3, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context0, 1);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_load_context_no_cell1_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSLoadContextNoCell1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 244), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell1Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell1Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell1_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell1TestVtable {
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
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell2Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSLoadContextNoCell2Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSLoadContextNoCell2Test {
    pub unsafe fn test_body(&self) {
        // The graph's context chain ends in a constant context (context_object1),
        // which has another outer context (context_object0).
        //
        //   context2 <-- context1 <-- context0 (=
        //   heap_constant_no_hole(context_object1))
        //   context_object1 <~~ context_object0

        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                nothing::<OuterContext>()
            )
        );
        let start = t.graph().new_node_2(t.common().start(0));
        t.graph().set_start(start);
        let empty = t.broker().empty_scope_info();
        let create_function_context = t.javascript().create_function_context(empty, 42, ScopeType::FUNCTION_SCOPE);
        let slot_value0 = <DirectHandle<HeapObject>>::from_handle_string(
            t.canonical_handle::<String, Tagged<String>, Handle_2<String>>(
                t.factory().internalize_utf8_string(string_view::of(c"0")).deref(),
            ),
        );
        let slot_value1 = <DirectHandle<HeapObject>>::from_handle_string(
            t.canonical_handle::<String, Tagged<String>, Handle_2<String>>(
                t.factory().internalize_utf8_string(string_view::of(c"1")).deref(),
            ),
        );
        let context_object0 = <DirectHandle<Context>>::from_handle_native_context(
            t.canonical_handle::<NativeContext, Tagged<NativeContext>, Handle_2<NativeContext>>(
                t.factory().new_native_context().deref(),
            ),
        );
        let context_object1 = new_canonical_context_for_testing(t, context_object0);
        context_object0.set_extension(slot_value0.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context_object1.set_extension(slot_value1.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let context0 = t.jsgraph().constant_no_hole_object_ref(
            make_ref_handle::<_, ContextRef>(t.broker(), context_object1).base.base,
            t.broker(),
        );
        let context1 = t.graph().new_node_with_3_nodes(create_function_context, context0, start, start);
        let context2 = t.graph().new_node_with_3_nodes(create_function_context, context1, start, start);
        let param = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        let branch = t.graph().new_node_with_2_nodes(
            t.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            param,
            start,
        );
        let control = t.graph().new_node_with_node(t.common().if_true(), branch);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        check!(!t.spec_().reduce(load).changed(), c"!t.spec()->Reduce(load).Changed()");
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        check!(!t.spec_().reduce(load).changed(), c"!t.spec()->Reduce(load).Changed()");
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(1, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context1, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(1, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context1, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context0, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, ContextField::EXTENSION_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_changes_to_value(load, slot_value1);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(3, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes(load, context_object0, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(3, ContextField::EXTENSION_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_changes_to_value(load, slot_value0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_load_context_no_cell2_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSLoadContextNoCell2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 322), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell2Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell2Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell2_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell2TestVtable {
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
pub struct JSContextSpecializationTestReduceJSLoadContextNoCell3Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSLoadContextNoCell3Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSLoadContextNoCell3Test {
    pub unsafe fn test_body(&self) {
        // Like in ReduceJSLoadContextNoCell1, the graph's context chain ends in the
        // incoming context parameter.  However, this time we provide a concrete
        // context for this parameter as the "specialization context".  We choose
        // context_object2 from ReduceJSLoadContextNoCell2 for this, so almost all
        // test expectations are the same as in ReduceJSLoadContextNoCell2.

        let slot_value0 = <DirectHandle<HeapObject>>::from_handle_string(
            TestWithNativeContext::factory(self).internalize_utf8_string(string_view::of(c"0")),
        );
        let slot_value1 = <DirectHandle<HeapObject>>::from_handle_string(
            TestWithNativeContext::factory(self).internalize_utf8_string(string_view::of(c"1")),
        );
        rt::scoped!(
            CanonicalHandles,
            canonical_handles = CanonicalHandles::new(TestWithIsolate::i_isolate(self), self.zone())
        );
        let context_object0 = <DirectHandle<Context>>::from_handle_native_context(
            canonical_handles.create_handle(TestWithNativeContext::factory(self).new_native_context()),
        );
        let context_object1 =
            canonical_handles.create_handle(new_context_for_testing(TestWithIsolate::i_isolate(self), context_object0));
        context_object0.set_extension(slot_value0.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context_object1.set_extension(slot_value1.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        rt::object!(
            t = ContextSpecializationTester::construct_with_handles(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                just(OuterContext::with_context(context_object1, 0)),
                canonical_handles.p()
            )
        );
        let start = t.graph().new_node_2(t.common().start(2));
        t.graph().set_start(start);
        let empty = t.broker().empty_scope_info();
        let create_function_context = t.javascript().create_function_context(empty, 42, ScopeType::FUNCTION_SCOPE);
        let context0 = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        let context1 = t.graph().new_node_with_3_nodes(create_function_context, context0, start, start);
        let context2 = t.graph().new_node_with_3_nodes(create_function_context, context1, start, start);
        let branch = t.graph().new_node_with_2_nodes(
            t.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            context0,
            start,
        );
        let control = t.graph().new_node_with_node(t.common().if_true(), branch);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        check!(!t.spec_().reduce(load).changed(), c"!t.spec()->Reduce(load).Changed()");
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(0, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        check!(!t.spec_().reduce(load).changed(), c"!t.spec()->Reduce(load).Changed()");
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(1, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context1, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(1, SLOT_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes_node(load, context1, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes(load, DirectHandle::from_handle(context_object1), 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(2, ContextField::EXTENSION_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_changes_to_value(load, slot_value1);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(3, SLOT_INDEX as usize, false),
            context2,
            start,
            control,
        );
        t.check_context_input_and_depth_changes(load, context_object0, 0);
        let load = t.graph().new_node_with_3_nodes(
            t.javascript().load_context_no_cell(3, ContextField::EXTENSION_INDEX as usize, true),
            context2,
            start,
            control,
        );
        t.check_changes_to_value(load, slot_value0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_load_context_no_cell3_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSLoadContextNoCell3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 417)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 417), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 417), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSLoadContextNoCell3Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSLoadContextNoCell3Test>::new_js_context_specialization_test_reduce_js_load_context_no_cell3_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSLoadContextNoCell3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_LOAD_CONTEXT_NO_CELL3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSLoadContextNoCell3TestVtable {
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
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell0Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSStoreContextNoCell0Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSStoreContextNoCell0Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                nothing::<OuterContext>()
            )
        );
        let start = t.graph().new_node_2(t.common().start(0));
        t.graph().set_start(start);
        // Make a context and initialize it a bit for this test.
        let native = Handle_2::<Context>::from_handle(
            t.canonical_handle::<NativeContext, Tagged<NativeContext>, Handle_2<NativeContext>>(
                t.factory().new_native_context().deref(),
            ),
        );
        let subcontext1 = <DirectHandle<Context>>::from_handle(new_canonical_context_for_testing(
            t,
            DirectHandle::from_handle(native),
        ));
        let subcontext2 = new_canonical_context_for_testing(t, subcontext1);
        let expected = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            t.canonical_handle::<String, Tagged<String>, Handle_2<String>>(
                t.factory().internalize_utf8_string(string_view::of(c"gboy!")).deref(),
            ),
        );
        let slot: i32 = 5;
        native.set_no_cell(slot, expected.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let const_context = t
            .jsgraph()
            .constant_no_hole_object_ref(make_ref_handle::<_, ContextRef>(t.broker(), native).base.base, t.broker());
        let deep_const_context = t.jsgraph().constant_no_hole_object_ref(
            make_ref_handle::<_, ContextRef>(t.broker(), subcontext2).base.base,
            t.broker(),
        );
        let param_context = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        // Mutable slot, constant context, depth = 0 => do nothing.
        let load = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(0, 0),
            const_context,
            const_context,
            start,
            start,
        );
        let r = t.spec_().reduce(load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, non-constant context, depth = 0 => do nothing.
        let load = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(0, 0),
            param_context,
            param_context,
            start,
            start,
        );
        let r = t.spec_().reduce(load);
        check!(!r.changed(), c"!r.Changed()");
        // Immutable slot, constant context, depth = 0 => do nothing.
        let load = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(0, slot as usize),
            const_context,
            const_context,
            start,
            start,
        );
        let r = t.spec_().reduce(load);
        check!(!r.changed(), c"!r.Changed()");
        // Mutable slot, constant context, depth > 0 => fold-in parent context.
        let load = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(2, ContextField::GLOBAL_EVAL_FUN_INDEX as usize),
            deep_const_context,
            deep_const_context,
            start,
            start,
        );
        let r = t.spec_().reduce(load);
        check!(r.changed(), c"r.Changed()");
        let new_context_input = NodeProperties::get_context_input(r.replacement());
        let _cmp = matches!(new_context_input.opcode(), IrOpcodeValue::HeapConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == new_context_input->opcode()");
        let match_ = HeapObjectMatcher::new(new_context_input);
        let _cmp = cmp_eq_impl_tagged_tagged(
            native.deref(),
            cast::<Context, HeapObject, _, Tagged<Context>>((*match_.resolved_value()).deref_heap_object()),
        );
        rt::check!(_cmp, v8_fatal, c"*native == Cast<Context>(*match.ResolvedValue())");
        let access = *context_access_of(r.replacement().op());
        let _cmp = cmp_eq_impl_10(ContextField::GLOBAL_EVAL_FUN_INDEX, access.index() as i32);
        rt::check!(_cmp, v8_fatal, c"Context::GLOBAL_EVAL_FUN_INDEX == static_cast<int>(access.index())");
        check_eq!(0, access.depth() as i32, c"0 == static_cast<int>(access.depth())");
        check_eq!(false, access.immutable(), c"false == access.immutable()");
        // Clean up so that verifiers don't complain.
        native.set_no_cell(
            slot,
            TaggedObject::from_tagged_impl(Smi::zero().base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell0_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSStoreContextNoCell0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 511)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 511), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 511), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell0Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell0Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell0_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell0TestVtable {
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
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSStoreContextNoCell1Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSStoreContextNoCell1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                nothing::<OuterContext>()
            )
        );
        let start = t.graph().new_node_2(t.common().start(0));
        t.graph().set_start(start);
        let empty = t.broker().empty_scope_info();
        let create_function_context = t.javascript().create_function_context(empty, 42, ScopeType::FUNCTION_SCOPE);
        let context0 = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        let context1 = t.graph().new_node_with_3_nodes(create_function_context, context0, start, start);
        let context2 = t.graph().new_node_with_3_nodes(create_function_context, context1, start, start);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(0, SLOT_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        check!(!t.spec_().reduce(store).changed(), c"!t.spec()->Reduce(store).Changed()");
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(1, SLOT_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes_node(store, context1, 0);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(2, SLOT_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes_node(store, context0, 0);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(3, SLOT_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes_node(store, context0, 1);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell1_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSStoreContextNoCell1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 577)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 577), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 577), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell1Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell1Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell1_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell1TestVtable {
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
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell2Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSStoreContextNoCell2Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSStoreContextNoCell2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            t = ContextSpecializationTester::construct(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                nothing::<OuterContext>()
            )
        );
        let start = t.graph().new_node_2(t.common().start(0));
        t.graph().set_start(start);
        let empty = t.broker().empty_scope_info();
        let create_function_context = t.javascript().create_function_context(empty, 42, ScopeType::FUNCTION_SCOPE);
        let slot_value0 = <DirectHandle<HeapObject>>::from_handle_string(
            t.canonical_handle::<String, Tagged<String>, Handle_2<String>>(
                t.factory().internalize_utf8_string(string_view::of(c"0")).deref(),
            ),
        );
        let slot_value1 = <DirectHandle<HeapObject>>::from_handle_string(
            t.canonical_handle::<String, Tagged<String>, Handle_2<String>>(
                t.factory().internalize_utf8_string(string_view::of(c"1")).deref(),
            ),
        );
        let context_object0 = <DirectHandle<Context>>::from_handle_native_context(
            t.canonical_handle::<NativeContext, Tagged<NativeContext>, Handle_2<NativeContext>>(
                t.factory().new_native_context().deref(),
            ),
        );
        let context_object1 = new_canonical_context_for_testing(t, context_object0);
        context_object0.set_extension(slot_value0.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context_object1.set_extension(slot_value1.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let context0 = t.jsgraph().constant_no_hole_object_ref(
            make_ref_handle::<_, ContextRef>(t.broker(), context_object1).base.base,
            t.broker(),
        );
        let context1 = t.graph().new_node_with_3_nodes(create_function_context, context0, start, start);
        let context2 = t.graph().new_node_with_3_nodes(create_function_context, context1, start, start);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(0, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        check!(!t.spec_().reduce(store).changed(), c"!t.spec()->Reduce(store).Changed()");
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(1, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes_node(store, context1, 0);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(2, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes_node(store, context0, 0);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(3, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes(store, context_object0, 0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell2_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSStoreContextNoCell2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 621)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 621), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 621), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell2Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell2Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell2_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell2TestVtable {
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
pub struct JSContextSpecializationTestReduceJSStoreContextNoCell3Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestReduceJSStoreContextNoCell3Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestReduceJSStoreContextNoCell3Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            CanonicalHandles,
            canonical_handles = CanonicalHandles::new(TestWithIsolate::i_isolate(self), self.zone())
        );
        let slot_value0 = <DirectHandle<HeapObject>>::from_handle_string(
            canonical_handles
                .create_handle(TestWithNativeContext::factory(self).internalize_utf8_string(string_view::of(c"0"))),
        );
        let slot_value1 = <DirectHandle<HeapObject>>::from_handle_string(
            canonical_handles
                .create_handle(TestWithNativeContext::factory(self).internalize_utf8_string(string_view::of(c"1"))),
        );
        let context_object0 = <DirectHandle<Context>>::from_handle_native_context(
            canonical_handles.create_handle(TestWithNativeContext::factory(self).new_native_context()),
        );
        let context_object1 =
            canonical_handles.create_handle(new_context_for_testing(TestWithIsolate::i_isolate(self), context_object0));
        context_object0.set_extension(slot_value0.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context_object1.set_extension(slot_value1.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        rt::object!(
            t = ContextSpecializationTester::construct_with_handles(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                just(OuterContext::with_context(context_object1, 0)),
                canonical_handles.p()
            )
        );
        let start = t.graph().new_node_2(t.common().start(2));
        t.graph().set_start(start);
        let empty = t.broker().empty_scope_info();
        let create_function_context = t.javascript().create_function_context(empty, 42, ScopeType::FUNCTION_SCOPE);
        let context0 = t.graph().new_node_with_node(t.common().parameter(0, Ptr::null()), start);
        let context1 = t.graph().new_node_with_3_nodes(create_function_context, context0, start, start);
        let context2 = t.graph().new_node_with_3_nodes(create_function_context, context1, start, start);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(0, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        check!(!t.spec_().reduce(store).changed(), c"!t.spec()->Reduce(store).Changed()");
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(1, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes_node(store, context1, 0);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(2, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes(store, DirectHandle::from_handle(context_object1), 0);
        let store = t.graph().new_node_with_4_nodes(
            t.javascript().store_context_no_cell(3, ContextField::EXTENSION_INDEX as usize),
            context2,
            context2,
            start,
            start,
        );
        t.check_context_input_and_depth_changes(store, context_object0, 0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_reduce_js_store_context_no_cell3_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSStoreContextNoCell3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 678)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 678), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 678), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestReduceJSStoreContextNoCell3Test>(TestFactoryImpl::<JSContextSpecializationTestReduceJSStoreContextNoCell3Test>::new_js_context_specialization_test_reduce_js_store_context_no_cell3_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestReduceJSStoreContextNoCell3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_REDUCE_JS_STORE_CONTEXT_NO_CELL3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestReduceJSStoreContextNoCell3TestVtable {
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
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestSpecializeJSFunctionToConstant1Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestSpecializeJSFunctionToConstant1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function() { var x = 1; function inc(a) { return a + x; } return inc; })()".p(),
                0
            )
        );
        t.check_call_f64(1.0, 0.0, 0.0);
        t.check_call_f64(2.0, 1.0, 0.0);
        t.check_call_f64(2.1, 1.1, 0.0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant1_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpecializeJSFunction_ToConstant1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 738)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 738), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 738), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant1Test>(TestFactoryImpl::<JSContextSpecializationTestSpecializeJSFunctionToConstant1Test>::new_js_context_specialization_test_specialize_js_function_to_constant1_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstant1TestVtable {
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
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant2Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestSpecializeJSFunctionToConstant2Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestSpecializeJSFunctionToConstant2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function() { var x = 1.5; var y = 2.25; var z = 3.75; function f(a) { return a - x + y - z; } return f; })()".p(), 0));
        t.check_call_f64(-3.0, 0.0, 0.0);
        t.check_call_f64(-2.0, 1.0, 0.0);
        t.check_call_f64(-1.9, 1.1, 0.0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant2_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpecializeJSFunction_ToConstant2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 748)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 748), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 748), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant2Test>(TestFactoryImpl::<JSContextSpecializationTestSpecializeJSFunctionToConstant2Test>::new_js_context_specialization_test_specialize_js_function_to_constant2_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstant2TestVtable {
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
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstant3Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestSpecializeJSFunctionToConstant3Test, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestSpecializeJSFunctionToConstant3Test {
    pub unsafe fn test_body(&self) {
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function() { var x = -11.5; function inc() { return (function(a) { return a + x; }); } return inc(); })()".p(), 0));
        t.check_call_f64(-11.5, 0.0, 0.0);
        t.check_call_f64(-10.5, 1.0, 0.0);
        t.check_call_f64(-10.4, 1.1, 0.0);
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant3_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpecializeJSFunction_ToConstant3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 758)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 758), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 758), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstant3Test>(TestFactoryImpl::<JSContextSpecializationTestSpecializeJSFunctionToConstant3Test>::new_js_context_specialization_test_specialize_js_function_to_constant3_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstant3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstant3TestVtable {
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
pub struct JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest, base: TestWithNativeContextAndZone);

impl JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest {
    pub unsafe fn test_body(&self) {
        {
            rt::local!(
                t = FunctionTester::construct(
                    TestWithIsolate::i_isolate(self),
                    c"(function() { if (false) { var x = 1; } function inc(a) { return x; } return inc; })()".p(),
                    0
                )
            ); // x is undefined!
            check!(
                is_undefined_object(
                    t.call_with_arg1_object_handle_object(t.new_number(0.0), t.new_number(0.0))
                        .to_handle_checked_2()
                        .deref_object()
                ),
                c"IsUndefined( *T.Call(T.NewNumber(0.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            check!(
                is_undefined_object(
                    t.call_with_arg1_object_handle_object(t.new_number(2.0), t.new_number(0.0))
                        .to_handle_checked_2()
                        .deref_object()
                ),
                c"IsUndefined( *T.Call(T.NewNumber(2.0), T.NewNumber(0.0)).ToHandleChecked())"
            );
            check!(
                is_undefined_object(
                    t.call_with_arg1_object_handle_object(t.new_number(-2.1), t.new_number(0.0))
                        .to_handle_checked_2()
                        .deref_object()
                ),
                c"IsUndefined( *T.Call(T.NewNumber(-2.1), T.NewNumber(0.0)).ToHandleChecked())"
            );
        }
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function() { if (false) { var x = 1; } function inc(a) { return a + x; } return inc; })()".p(),
                0
            )
        ); // x is undefined!
        check!(
            is_nan(
                t.call_with_arg1_object_handle_object(t.new_number(0.0), t.new_number(0.0))
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"IsNaN(*T.Call(T.NewNumber(0.0), T.NewNumber(0.0)).ToHandleChecked())"
        );
        check!(
            is_nan(
                t.call_with_arg1_object_handle_object(t.new_number(2.0), t.new_number(0.0))
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"IsNaN(*T.Call(T.NewNumber(2.0), T.NewNumber(0.0)).ToHandleChecked())"
        );
        check!(
            is_nan(
                t.call_with_arg1_object_handle_object(t.new_number(-2.1), t.new_number(0.0))
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"IsNaN(*T.Call(T.NewNumber(-2.1), T.NewNumber(0.0)).ToHandleChecked())"
        );
    }
}

pub static JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_context_specialization_test_specialize_js_function_to_constant_uninit_test_test_info() {
    *JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSContextSpecializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpecializeJSFunction_ToConstant_uninit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 769)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 769), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-context-specialization-unittest.cc".p(), 769), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest>(TestFactoryImpl::<JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest>::new_js_context_specialization_test_specialize_js_function_to_constant_uninit_test())).0).release().cast())
    };
}

impl JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_TEST_SPECIALIZE_JS_FUNCTION_TO_CONSTANT_UNINIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSContextSpecializationTestSpecializeJSFunctionToConstantUninitTestVtable {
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
