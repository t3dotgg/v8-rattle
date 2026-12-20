// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-builder-unittest.cc

use crate::imports::strcmp;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrI8Array, UniquePtrMaglevCompilationInfo,
    UniquePtrMaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest,
    UniquePtrMaglevGraphBuilderTestLoopEffectEpochComparisonTest,
    UniquePtrMaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest,
    UniquePtrMaglevGraphBuilderTestTrailingArgumentsRemovalTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest, UniquePtrPersistentHandles, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_not_null, check_null, v8_fatal};
use crate::src::common::globals::AllocationType;
use crate::src::compiler::heap_refs::{MapRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    AllocationBlock, CallKnownJSFunction, FIXED_INPUT_COUNT_4, InlinedAllocation, Node, NodeBase, RootConstant,
    StoreMap, VarargsNodeTMixinCallKnownJSFunction,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::utility::make_pair;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_root_index;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_maglev_graph_builder_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_ptr,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl MaglevGraphBuilderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) = &raw const MAGLEV_GRAPH_BUILDER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct MaglevGraphBuilderTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTest),
    pub setup: unsafe fn(*mut MaglevGraphBuilderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_VTABLE: rt::Const<(rt::VTable<MaglevGraphBuilderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevGraphBuilderTestVtable {
            destroy: MaglevGraphBuilderTest::destroy,
            delete: |p0| unsafe {
                MaglevGraphBuilderTest::destroy(p0);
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
pub struct MaglevGraphBuilderTestLoopEffectEpochComparisonTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestLoopEffectEpochComparisonTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        rt::object!(
            non_eager_inlining = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev_non_eager_inlining, true)
        );
        rt::object!(
            optimistic_loops =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev_optimistic_peeled_loops, true)
        );
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for peeling in rt::values(range.begin(), range.end()) {
                rt::object!(
                    loop_peeling = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev_loop_peeling, peeling)
                );
                {
                    let mut t_2 = rt::room!([bool; 2]);
                    *(&raw mut t_2 as *mut bool) = false;
                    *(&raw mut t_2 as *mut bool).add(1) = true;
                    let range_2 = initializer_list::<bool> { __begin: &raw mut t_2 as *const bool, __size: 2 };
                    for has_effects in rt::values(range_2.begin(), range_2.end()) {
                        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext,
                        )));
                        rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct_with_s(c"\n        function f(object, n) {\n          let result = 0;\n          for (let i = 0; i < n; ++i) {\n            result += i;\n      ".as_ptr(), rt::zeroed!(allocator<i8>)));
                        if has_effects {
                            <basic_string<i8>>::add_assign_2(script, c"object.x = i;".as_ptr());
                        }
                        <basic_string<i8>>::add_assign_2(script, c"\n          }\n          return result;\n        }\n        %PrepareFunctionForOptimization(f);\n        f({x: 0}, 10);\n        (f)\n      ".as_ptr());
                        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
                            this as *mut WithInternalIsolateMixinTestWithContext,
                            <basic_string<i8>>::c_str(script),
                        );
                        rt::scoped!(
                            UniquePtrMaglevCompilationInfo,
                            info = MaglevCompilationInfo::make(
                                WithInternalIsolateMixinTestWithContext::isolate(
                                    this as *const WithInternalIsolateMixinTestWithContext
                                ),
                                function,
                                BytecodeOffset::none()
                            )
                        );
                        MaglevCompilationInfo::set_graph_labeller(
                            info.arrow(),
                            rt::new_at(
                                rt::operator_new(size_of::<MaglevGraphLabeller>()) as *mut MaglevGraphLabeller,
                                MaglevGraphLabeller::new(),
                            ),
                        );
                        rt::object!(
                            graph_labeller_scope = MaglevGraphLabellerScope::construct(
                                MaglevCompilationInfo::graph_labeller(info.arrow())
                            )
                        );
                        let graph = Graph::make(info.get());
                        rt::object!(
                            persistent_scope =
                                PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                                    this as *const WithInternalIsolateMixinTestWithContext
                                ))
                        );
                        rt::object!(
                            graph_builder = MaglevGraphBuilder::construct(
                                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                                    this as *const WithInternalIsolateMixinTestWithContext
                                )),
                                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                                graph,
                                std::ptr::null_mut::<MaglevCallerDetails>()
                            )
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(MaglevGraphBuilder::build(
                                        graph_builder
                                    )),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_4, basic_string<i8>);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::construct(t_3.p());
                                    let a = t_3.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_5.p(),
                                        TestPartResultType::FatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc"
                                                .as_ptr(),
                                            __size: 60,
                                            _of: std::marker::PhantomData,
                                        },
                                        58,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_4.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"graph_builder.Build()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_4.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_5.live(), a);
                                }
                                return;
                            }
                        }
                        let mut loop_count: i32 = 0;
                        let range_3 = Graph::blocks(graph);
                        for block in rt::values(
                            ZoneVector::<*mut BasicBlock>::begin(range_3),
                            ZoneVector::<*mut BasicBlock>::end(range_3),
                        ) {
                            if !BasicBlock::is_loop(block) {
                                continue;
                            }
                            loop_count = loop_count.wrapping_add(1);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<bool, bool>(
                                    &raw mut gtest_ar,
                                    c"has_effects".as_ptr(),
                                    c"block->state()->AsLoopHeader()->loop_has_effects()".as_ptr(),
                                    &raw const has_effects,
                                    &LoopMergePointInterpreterFrameState::loop_has_effects(
                                        MergePointInterpreterFrameState::as_loop_header(BasicBlock::state(block)),
                                    ),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_3, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::construct(t_3.p());
                                        let a = t_3.live() as *const Message;
                                        AssertHelper::construct(
                                            t_4.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                                            64,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_4.live(), a);
                                    }
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"loop_count".as_ptr(),
                                &1,
                                &raw const loop_count,
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::construct(t_3.p());
                                    let a = t_3.live() as *const Message;
                                    AssertHelper::construct(
                                        t_4.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                                        66,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_4.live(), a);
                                }
                            }
                        }
                        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0
                            as *mut UniquePtrPersistentHandles;
                    }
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
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestLoopEffectEpochComparisonTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopEffectEpochComparison".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrMaglevGraphBuilderTestLoopEffectEpochComparisonTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestLoopEffectEpochComparisonTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestLoopEffectEpochComparisonTest>::new_maglev_graph_builder_test_loop_effect_epoch_comparison_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTestLoopEffectEpochComparisonTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_LOOP_EFFECT_EPOCH_COMPARISON_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestLoopEffectEpochComparisonTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestLoopEffectEpochComparisonTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestLoopEffectEpochComparisonTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestLoopEffectEpochComparisonTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestLoopEffectEpochComparisonTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestLoopEffectEpochComparisonTest),
    pub setup:
        unsafe fn(*mut MaglevGraphBuilderTestLoopEffectEpochComparisonTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_LOOP_EFFECT_EPOCH_COMPARISON_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestLoopEffectEpochComparisonTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestLoopEffectEpochComparisonTestVtable {
        destroy: MaglevGraphBuilderTestLoopEffectEpochComparisonTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestLoopEffectEpochComparisonTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestLoopEffectEpochComparisonTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_unique_node<T: Copy, const N: u16>(graph: *mut Graph) -> *mut T {
    let mut target: *mut T = std::ptr::null_mut::<T>();
    let range = Graph::blocks(graph);
    for block in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range)) {
        let range_2 = BasicBlock::nodes(block);
        for node in rt::values(ZoneVector::<*mut Node>::begin(range_2), ZoneVector::<*mut Node>::end(range_2)) {
            if NodeBase::is::<N>(node as *const NodeBase) {
                check_null!(target, c"(target) == nullptr");
                target = NodeBase::cast::<T>(node as *mut NodeBase);
            }
        }
    }
    check_not_null!(target, c"(target) != nullptr");
    target
}

pub unsafe fn count_nodes<const N: u16>(graph: *mut Graph) -> i32 {
    let mut count: i32 = 0;
    let range = Graph::blocks(graph);
    for block in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range)) {
        let range_2 = BasicBlock::nodes(block);
        for node in rt::values(ZoneVector::<*mut Node>::begin(range_2), ZoneVector::<*mut Node>::end(range_2)) {
            if NodeBase::is::<N>(node as *const NodeBase) {
                count = count.wrapping_add(1);
            }
        }
    }
    count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestTrailingArgumentsRemovalTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestTrailingArgumentsRemovalTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = true;
            *(&raw mut t as *mut bool).add(1) = false;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for strict in rt::values(range.begin(), range.end()) {
                let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                )));
                rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct());
                if strict {
                    <basic_string<i8>>::add_assign_2(script, c"'use strict'\n".as_ptr());
                }
                <basic_string<i8>>::add_assign_2(script, c"\n      function f(a, b) { return a + b; }\n      function g(a, b, c, d) { return f(a, b, c, d); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4);\n      (g)\n    ".as_ptr());
                let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
                    this as *mut WithInternalIsolateMixinTestWithContext,
                    <basic_string<i8>>::c_str(script),
                );
                check_eq_4!(
                    strict,
                    SharedFunctionInfo::can_only_access_fixed_formal_parameters(
                        JSFunction::shared(function.arrow().arrow()).arrow()
                    ),
                    c"strict == function->shared()->CanOnlyAccessFixedFormalParameters()"
                );
                rt::scoped!(
                    UniquePtrMaglevCompilationInfo,
                    info = MaglevCompilationInfo::make(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ),
                        function,
                        BytecodeOffset::none()
                    )
                );
                let graph = Graph::make(info.get());
                rt::object!(
                    persistent_scope =
                        PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ))
                );
                rt::object!(
                    graph_builder = MaglevGraphBuilder::construct(
                        Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        )),
                        MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                        graph,
                        std::ptr::null_mut::<MaglevCallerDetails>()
                    )
                );
                check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
                let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(
                    graph,
                );
                check_eq!(
                    if strict { 2 } else { 4 },
                    VarargsNodeTMixinCallKnownJSFunction::num_args(func as *const VarargsNodeTMixinCallKnownJSFunction),
                    c"strict ? 2 : 4 == func->num_args()"
                );
                rt::scoped!(
                    UniquePtrI8Array,
                    callee = String::to_c_string(
                        SharedFunctionInfo::name(
                            SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func))
                                .arrow()
                                .arrow()
                        )
                        .arrow(),
                        std::ptr::null_mut::<usize>()
                    )
                );
                check_eq!(0, strcmp(c"f".as_ptr(), callee.get()), c"0 == strcmp(\"f\", callee.get())");
                &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
            }
        }
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_trailing_arguments_removal_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestTrailingArgumentsRemovalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrailingArgumentsRemoval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrMaglevGraphBuilderTestTrailingArgumentsRemovalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestTrailingArgumentsRemovalTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestTrailingArgumentsRemovalTest>::new_maglev_graph_builder_test_trailing_arguments_removal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTestTrailingArgumentsRemovalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestTrailingArgumentsRemovalTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestTrailingArgumentsRemovalTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestTrailingArgumentsRemovalTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestTrailingArgumentsRemovalTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestTrailingArgumentsRemovalTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestTrailingArgumentsRemovalTest),
    pub setup: unsafe fn(*mut MaglevGraphBuilderTestTrailingArgumentsRemovalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestTrailingArgumentsRemovalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestTrailingArgumentsRemovalTestVtable {
        destroy: MaglevGraphBuilderTestTrailingArgumentsRemovalTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestTrailingArgumentsRemovalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestTrailingArgumentsRemovalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct_with_s(c"\n      'use strict'\n      function f(a, b) { return b; }\n      function g(a, b) { return f(a, b); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2);\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator<i8>)));
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            <basic_string<i8>>::c_str(script),
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        rt::object!(
            persistent_scope = PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        check_eq!(
            2,
            VarargsNodeTMixinCallKnownJSFunction::num_args(func as *const VarargsNodeTMixinCallKnownJSFunction),
            c"2 == func->num_args()"
        );
        rt::scoped!(
            UniquePtrI8Array,
            callee = String::to_c_string(
                SharedFunctionInfo::name(
                    SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).arrow().arrow()
                )
                .arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get()), c"0 == strcmp(\"f\", callee.get())");
        // First arg has been eliminated.
        let _cmp = cmp_eq_impl_root_index(
            RootConstant::index(NodeBase::cast::<RootConstant>(
                &raw mut (*VarargsNodeTMixinCallKnownJSFunction::arg::<{ FIXED_INPUT_COUNT_4 }>(
                    func as *mut VarargsNodeTMixinCallKnownJSFunction,
                    0,
                )
                .node())
                .base
                .base,
            )),
            RootIndex::OptimizedOut,
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(0).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnusedArgumentsRemoval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestUnusedArgumentsRemovalTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestUnusedArgumentsRemovalTest>::new_maglev_graph_builder_test_unused_arguments_removal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalTest),
    pub setup: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestUnusedArgumentsRemovalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalTestVtable {
        destroy: MaglevGraphBuilderTestUnusedArgumentsRemovalTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestUnusedArgumentsRemovalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestUnusedArgumentsRemovalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for the unused-parameter replacement loop bounding on
/// `sizeof(unused_parameter_bits)` (== 4) instead of the highest set bit. An
/// unused parameter at an index >= 4 must still be replaced by OptimizedOut.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        // The 6th parameter (index 5) is unused; all others are used.
        rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct_with_s(c"\n      'use strict'\n      function f(a, b, c, d, e, unused) { return a + b + c + d + e; }\n      function g(a, b, c, d, e, h) { return f(a, b, c, d, e, h); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4, 5, 6);\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator<i8>)));
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            <basic_string<i8>>::c_str(script),
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        rt::object!(
            persistent_scope = PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        // No trailing arguments to remove: all 6 are formal parameters.
        check_eq!(
            6,
            VarargsNodeTMixinCallKnownJSFunction::num_args(func as *const VarargsNodeTMixinCallKnownJSFunction),
            c"6 == func->num_args()"
        );
        rt::scoped!(
            UniquePtrI8Array,
            callee = String::to_c_string(
                SharedFunctionInfo::name(
                    SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).arrow().arrow()
                )
                .arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get()), c"0 == strcmp(\"f\", callee.get())");
        // The unused parameter at index 5 must have been replaced.
        let _cmp = cmp_eq_impl_root_index(
            RootConstant::index(NodeBase::cast::<RootConstant>(
                &raw mut (*VarargsNodeTMixinCallKnownJSFunction::arg::<{ FIXED_INPUT_COUNT_4 }>(
                    func as *mut VarargsNodeTMixinCallKnownJSFunction,
                    5,
                )
                .node())
                .base
                .base,
            )),
            RootIndex::OptimizedOut,
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(5).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_high_index_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnusedArgumentsRemovalHighIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                166,
            ),
            UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest>,
                >(TestFactoryImplVtable::<
                    MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest,
                >::new_maglev_graph_builder_test_unused_arguments_removal_high_index_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for the unused-parameter replacement loop bounding on
        // `sizeof(unused_parameter_bits)` (== 4) instead of the highest set bit. An
        // unused parameter at an index >= 4 must still be replaced by OptimizedOut.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest),
    pub setup:
        unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTestVtable {
        destroy: MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for the truncation path: when the callee is invoked with more
/// arguments than it has formal parameters, the trailing arguments are dropped
/// and unused parameters (including ones at high indices) must still be replaced
/// by OptimizedOut, without indexing past the truncated argument list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        // `f` has 5 formal parameters; the 5th (index 4) is unused. It is called with
        // 6 arguments, so the call is truncated down to 5 arguments.
        rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct_with_s(c"\n      'use strict'\n      function f(a, b, c, d, unused) { return a + b + c + d; }\n      function g(a, b, c, d, e, h) { return f(a, b, c, d, e, h); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4, 5, 6);\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator<i8>)));
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            <basic_string<i8>>::c_str(script),
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        rt::object!(
            persistent_scope = PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        // The trailing 6th argument has been dropped, leaving the 5 formal params.
        check_eq!(
            5,
            VarargsNodeTMixinCallKnownJSFunction::num_args(func as *const VarargsNodeTMixinCallKnownJSFunction),
            c"5 == func->num_args()"
        );
        rt::scoped!(
            UniquePtrI8Array,
            callee = String::to_c_string(
                SharedFunctionInfo::name(
                    SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).arrow().arrow()
                )
                .arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get()), c"0 == strcmp(\"f\", callee.get())");
        // The unused parameter at index 4 must have been replaced.
        let _cmp = cmp_eq_impl_root_index(
            RootConstant::index(NodeBase::cast::<RootConstant>(
                &raw mut (*VarargsNodeTMixinCallKnownJSFunction::arg::<{ FIXED_INPUT_COUNT_4 }>(
                    func as *mut VarargsNodeTMixinCallKnownJSFunction,
                    4,
                )
                .node())
                .base
                .base,
            )),
            RootIndex::OptimizedOut,
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(4).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_with_truncation_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnusedArgumentsRemovalWithTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest>::new_maglev_graph_builder_test_unused_arguments_removal_with_truncation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for the truncation path: when the callee is invoked with more
        // arguments than it has formal parameters, the trailing arguments are dropped
        // and unused parameters (including ones at high indices) must still be replaced
        // by OptimizedOut, without indexing past the truncated argument list.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest),
    pub setup: unsafe fn(
        *mut MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTestVtable {
        destroy: MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for `unused_parameter_bits` being stored as a 31-bit pattern
/// in a Smi: reading it back used to sign-extend bit 30 into the upper bits.
/// With exactly 31 used-or-tracked parameters where the 31st parameter (index
/// 30) is unused, the sign extension would incorrectly mark the 32nd parameter
/// (index 31) as unused and replace it with OptimizedOut.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        // `f` has 32 parameters. Only the last one (index 31) is used; all of the
        // first 31 parameters (indices 0..30) are unused, yielding unused-parameter
        // bits of 0x7FFFFFFF. The used parameter at index 31 must NOT be replaced.
        rt::object!(basic_string<i8>, script = <basic_string<i8>>::construct_with_s(c"\n      'use strict'\n      function f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13,\n                 p14, p15, p16, p17, p18, p19, p20, p21, p22, p23, p24, p25,\n                 p26, p27, p28, p29, p30, p31) {\n        return p31;\n      }\n      function g() {\n        return f(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,\n                 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);\n      }\n      %PrepareFunctionForOptimization(g);\n      g();\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator<i8>)));
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            <basic_string<i8>>::c_str(script),
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        rt::object!(
            persistent_scope = PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        check_eq!(
            32,
            VarargsNodeTMixinCallKnownJSFunction::num_args(func as *const VarargsNodeTMixinCallKnownJSFunction),
            c"32 == func->num_args()"
        );
        rt::scoped!(
            UniquePtrI8Array,
            callee = String::to_c_string(
                SharedFunctionInfo::name(
                    SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).arrow().arrow()
                )
                .arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get()), c"0 == strcmp(\"f\", callee.get())");
        // The used parameter at index 31 must NOT have been replaced.
        let arg31 = NodeBase::try_cast::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(
            &raw mut (*VarargsNodeTMixinCallKnownJSFunction::arg::<{ FIXED_INPUT_COUNT_4 }>(
                func as *mut VarargsNodeTMixinCallKnownJSFunction,
                31,
            )
            .node())
            .base
            .base,
        );
        check!(
            arg31.is_null() || !matches!(RootConstant::index(arg31), RootIndex::OptimizedOut),
            c"arg31 == nullptr || arg31->index() != RootIndex::kOptimizedOut"
        );
        // The unused parameter at index 30 must have been replaced.
        let _cmp = cmp_eq_impl_root_index(
            RootConstant::index(NodeBase::cast::<RootConstant>(
                &raw mut (*VarargsNodeTMixinCallKnownJSFunction::arg::<{ FIXED_INPUT_COUNT_4 }>(
                    func as *mut VarargsNodeTMixinCallKnownJSFunction,
                    30,
                )
                .node())
                .base
                .base,
            )),
            RootIndex::OptimizedOut,
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(30).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_sign_extension_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnusedArgumentsRemovalSignExtension".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest>::new_maglev_graph_builder_test_unused_arguments_removal_sign_extension_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for `unused_parameter_bits` being stored as a 31-bit pattern
        // in a Smi: reading it back used to sign-extend bit 30 into the upper bits.
        // With exactly 31 used-or-tracked parameters where the 31st parameter (index
        // 30) is unused, the sign extension would incorrectly mark the 32nd parameter
        // (index 31) as unused and replace it with OptimizedOut.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest),
    pub setup: unsafe fn(
        *mut MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTestVtable {
        destroy: MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(this as *mut WithInternalIsolateMixinTestWithContext, c"\n      function f() { return {}; }\n      %PrepareFunctionForOptimization(f);\n      f();\n      (f)\n    ".as_ptr());
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        JSHeapBroker::attach_local_isolate_for_maglev(
            MaglevCompilationInfo::broker(info.arrow()),
            info.get(),
            Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )),
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
        let mut object_map =
            StoreMap::map(get_unique_node::<StoreMap, { NodeBase::OPCODE_OF_STORE_MAP as u16 }>(graph));
        let block = *ZoneVector::<*mut BasicBlock>::back(Graph::blocks(graph));
        ZoneVector::<*mut Node>::clear(BasicBlock::nodes(block));
        MaglevGraphBuilder::set_current_block(graph_builder, block);
        let allocate = MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure {
            graph_builder,
            object_map: &raw mut object_map,
        };
        let young_1 = MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure::call(
            &raw const allocate,
            AllocationType::Young,
        );
        let young_2 = MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure::call(
            &raw const allocate,
            AllocationType::Young,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut AllocationBlock, *mut AllocationBlock>(
                &raw mut gtest_ar,
                c"young_1->allocation_block()".as_ptr(),
                c"young_2->allocation_block()".as_ptr(),
                &InlinedAllocation::allocation_block(young_1),
                &InlinedAllocation::allocation_block(young_2),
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
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        MaglevGraphBuilder::try_elide_write_barrier_for_allocation(
                            graph_builder,
                            &raw mut (*young_1).base.base.base.base,
                            &raw mut (*young_2).base.base.base.base
                        )
                    ),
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
                            __data: c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.TryElideWriteBarrierForAllocation(young_1, young_2)".as_ptr(),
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
        let old_1 = MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure::call(
            &raw const allocate,
            AllocationType::Old,
        );
        let old_2 = MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure::call(
            &raw const allocate,
            AllocationType::Old,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<AllocationBlock>(
                &raw mut gtest_ar,
                c"young_2->allocation_block()".as_ptr(),
                c"old_1->allocation_block()".as_ptr(),
                &InlinedAllocation::allocation_block(young_2),
                &InlinedAllocation::allocation_block(old_1),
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
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut AllocationBlock, *mut AllocationBlock>(
                &raw mut gtest_ar,
                c"old_1->allocation_block()".as_ptr(),
                c"old_2->allocation_block()".as_ptr(),
                &InlinedAllocation::allocation_block(old_1),
                &InlinedAllocation::allocation_block(old_2),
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
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        MaglevGraphBuilder::try_elide_write_barrier_for_allocation(
                            graph_builder,
                            &raw mut (*old_1).base.base.base.base,
                            &raw mut (*old_2).base.base.base.base
                        )
                    ),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.TryElideWriteBarrierForAllocation(old_1, old_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MaglevGraphBuilder::flush_nodes_to_block(graph_builder);
        let mut store_map_count: i32 = 0;
        let range = BasicBlock::nodes(block);
        for node in rt::values(ZoneVector::<*mut Node>::begin(range), ZoneVector::<*mut Node>::end(range)) {
            let store_map =
                NodeBase::try_cast::<StoreMap, { NodeBase::OPCODE_OF_STORE_MAP as u16 }>(node as *mut NodeBase);
            if !store_map.is_null() {
                store_map_count = store_map_count.wrapping_add(1);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"store_map->ValueInput().node() == young_1 || store_map->ValueInput().node() == young_2"
                            .as_ptr(),
                        c"store_map->NoWriteBarrier()".as_ptr(),
                        &(StoreMap::value_input(store_map).node() == &raw mut (*young_1).base.base.base.base
                            || StoreMap::value_input(store_map).node() == &raw mut (*young_2).base.base.base.base),
                        &StoreMap::no_write_barrier(store_map),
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
                                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                                333,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"store_map_count".as_ptr(),
                &4,
                &raw const store_map_count,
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
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        JSHeapBroker::detach_local_isolate_for_maglev(MaglevCompilationInfo::broker(info.arrow()), info.get());
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_old_inlined_allocation_folding_and_write_barriers_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OldInlinedAllocationFoldingAndWriteBarriers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrMaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest>::new_maglev_graph_builder_test_old_inlined_allocation_folding_and_write_barriers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure {
    pub graph_builder: *mut MaglevGraphBuilder,
    pub object_map: *mut MapRef,
}

impl MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: AllocationType) -> *mut InlinedAllocation {
        NodeBase::cast::<InlinedAllocation>(
            &raw mut (*MaglevGraphBuilder::build_inlined_allocation(
                (*this).graph_builder,
                MaglevGraphBuilder::create_js_object((*this).graph_builder, *(*this).object_map),
                type_,
            )
            .base
            .value())
            .base
            .base,
        )
    }
}

impl MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest),
    pub setup: unsafe fn(
        *mut MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestVtable {
        destroy: MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest {
    pub base: MaglevGraphBuilderTest,
}

impl MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        rt::object!(
            non_eager_inlining =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev_non_eager_inlining, false)
        );
        let build_graph_for =
            MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestTestBodyClosure { this_: this };
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )));
            rt::scoped!(pair<UniquePtrMaglevCompilationInfo, *mut Graph>, parts = MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestTestBodyClosure::call(&raw const build_graph_for, c"\n      class A {}\n      class B {}\n      class Base1 {\n        constructor(ctor) { return new ctor(); }\n      }\n      function f1(ctor) { return new Base1(ctor); }\n      %PrepareFunctionForOptimization(Base1);\n      %PrepareFunctionForOptimization(f1);\n      f1(A);\n      f1(B);\n      (f1)\n    ".as_ptr()));
            let graph = &raw mut parts.second;
            check_eq!(
                1,
                count_nodes::<{ NodeBase::OPCODE_OF_CONSTRUCT as u16 }>(*graph),
                c"1 == countNodes<Construct>(graph)"
            );
            check_eq!(
                0,
                count_nodes::<{ NodeBase::OPCODE_OF_CHECK_CONSTRUCT_RESULT as u16 }>(*graph),
                c"0 == countNodes<CheckConstructResult>(graph)"
            );
        }
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )));
            rt::scoped!(pair<UniquePtrMaglevCompilationInfo, *mut Graph>, parts = MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestTestBodyClosure::call(&raw const build_graph_for, c"\n      class Base2 {\n        constructor(ctor, arr) { return new ctor(...arr); }\n      }\n      function f2(ctor, arr) { return new Base2(ctor, arr); }\n      %PrepareFunctionForOptimization(Base2);\n      %PrepareFunctionForOptimization(f2);\n      f2(A, [1]);\n      f2(B, [1, 2]);\n      (f2)\n    ".as_ptr()));
            let graph = &raw mut parts.second;
            check_eq!(
                1,
                count_nodes::<{ NodeBase::OPCODE_OF_CONSTRUCT_WITH_SPREAD as u16 }>(*graph),
                c"1 == countNodes<ConstructWithSpread>(graph)"
            );
            check_eq!(
                0,
                count_nodes::<{ NodeBase::OPCODE_OF_CHECK_CONSTRUCT_RESULT as u16 }>(*graph),
                c"0 == countNodes<CheckConstructResult>(graph)"
            );
        }
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )));
            rt::scoped!(pair<UniquePtrMaglevCompilationInfo, *mut Graph>, parts = MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestTestBodyClosure::call(&raw const build_graph_for, c"\n      class Base3 {\n        constructor(ctor, args) { return new ctor(...args); }\n      }\n      function f3(ctor, ...args) { return new Base3(ctor, args); }\n      %PrepareFunctionForOptimization(Base3);\n      %PrepareFunctionForOptimization(f3);\n      f3(A, 1);\n      f3(B, 1, 2);\n      (f3)\n    ".as_ptr()));
            let graph = &raw mut parts.second;
            check_eq!(
                1,
                count_nodes::<{ NodeBase::OPCODE_OF_CONSTRUCT_FORWARD_VARARGS as u16 }>(*graph),
                c"1 == countNodes<ConstructForwardVarargs>(graph)"
            );
            check_eq!(
                0,
                count_nodes::<{ NodeBase::OPCODE_OF_CHECK_CONSTRUCT_RESULT as u16 }>(*graph),
                c"0 == countNodes<CheckConstructResult>(graph)"
            );
        }
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_construct_nodes_have_js_receiver_static_type_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstructNodesHaveJSReceiverStaticType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_builder_test(),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrMaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest>>(TestFactoryImplVtable::<MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest>::new_maglev_graph_builder_test_construct_nodes_have_js_receiver_static_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestTestBodyClosure {
    pub this_: *mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest,
}

impl MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, script: *const i8) -> pair<UniquePtrMaglevCompilationInfo, *mut Graph> {
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            (*this).this_ as *mut WithInternalIsolateMixinTestWithContext,
            script,
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        JSHeapBroker::attach_local_isolate_for_maglev(
            MaglevCompilationInfo::broker(info.arrow()),
            info.get(),
            Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
            )),
        );
        let mut graph = Graph::make(info.get());
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        check!(MaglevGraphBuilder::build(graph_builder), c"graph_builder.Build()");
        JSHeapBroker::detach_local_isolate_for_maglev(MaglevCompilationInfo::broker(info.arrow()), info.get());
        make_pair(&raw mut info, &raw mut graph)
    }
}

impl MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphBuilderTest::construct(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphBuilderTest::destroy(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest),
    pub set_up: unsafe fn(*mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest),
    pub tear_down: unsafe fn(*mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest),
    pub test_body: unsafe fn(*mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest),
    pub setup: unsafe fn(
        *mut MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestVtable {
        destroy: MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
