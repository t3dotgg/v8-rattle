// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-builder-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrMaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest,
    UniquePtrMaglevGraphBuilderTestLoopEffectEpochComparisonTest,
    UniquePtrMaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest,
    UniquePtrMaglevGraphBuilderTestTrailingArgumentsRemovalTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalTest,
    UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::utility::{PairMaglevCompilationInfo, make_pair};
use crate::src::base::logging::{check, check_eq, check_not_null, check_null, v8_fatal};
use crate::src::common::globals::AllocationType;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_ir::{
    AllocationBlock, CallKnownJSFunction, InlinedAllocation, NodeBase, RootConstant, StoreMap,
    VarargsNodeTMixinCallKnownJSFunction,
};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_maglev_graph_builder_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_eq_2,
    expect_false, expect_ne, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(MaglevGraphBuilderTest, base: TestWithNativeContextAndZone);

impl MaglevGraphBuilderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: MaglevGraphBuilderTestVtable {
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
pub struct MaglevGraphBuilderTestLoopEffectEpochComparisonTest {
    pub base: MaglevGraphBuilderTest,
}

rt::derives!(MaglevGraphBuilderTestLoopEffectEpochComparisonTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestLoopEffectEpochComparisonTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        rt::object!(
            non_eager_inlining = FlagScope::<bool>::construct(V8_FLAGS.p().maglev_non_eager_inlining.p(), true)
        );
        rt::object!(
            optimistic_loops = FlagScope::<bool>::construct(V8_FLAGS.p().maglev_optimistic_peeled_loops.p(), true)
        );
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range = initializer_list::<bool>::of(t.p().raw());
        for peeling in rt::values(range.begin(), range.end()) {
            rt::object!(loop_peeling = FlagScope::<bool>::construct(V8_FLAGS.p().maglev_loop_peeling.p(), peeling));
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range_2 = initializer_list::<bool>::of(t_2.p().raw());
            for has_effects in rt::values(range_2.begin(), range_2.end()) {
                let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
                rt::scoped!(string, script = string::with_value(c"\n        function f(object, n) {\n          let result = 0;\n          for (let i = 0; i < n; ++i) {\n            result += i;\n      ".p(), rt::zeroed!(allocator<i8>)));
                if has_effects {
                    script.add_assign_2(c"object.x = i;".p());
                }
                script.add_assign_2(c"\n          }\n          return result;\n        }\n        %PrepareFunctionForOptimization(f);\n        f({x: 0}, 10);\n        (f)\n      ".p());
                let function = TestWithNativeContext::run_js_js_function(self, script.c_str());
                rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
                info.set_graph_labeller(rt::new_at(
                    rt::operator_new(size_of::<MaglevGraphLabeller>()).cast::<MaglevGraphLabeller>(),
                    MaglevGraphLabeller::new(),
                ));
                rt::object!(graph_labeller_scope = MaglevGraphLabellerScope::construct(info.graph_labeller()));
                let graph = Graph::make(info.get());
                rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
                rt::object!(
                    graph_builder = MaglevGraphBuilder::construct(
                        TestWithNativeContext::isolate(self).as_local_isolate(),
                        info.toplevel_compilation_unit(),
                        graph,
                        Ptr::null()
                    )
                );
                assert_true!(
                    graph_builder.build(),
                    c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
                    c"graph_builder.Build()",
                    58
                );
                let mut loop_count: i32 = 0;
                let range_3 = graph.blocks();
                for block in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                    if !block.is_loop() {
                        continue;
                    }
                    loop_count = loop_count.wrapping_add(1);
                    expect_eq_2!(
                        has_effects.p(),
                        Ptr::to(&mut block.state().as_loop_header().loop_has_effects()),
                        bool,
                        bool,
                        c"has_effects",
                        c"block->state()->AsLoopHeader()->loop_has_effects()",
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
                        64
                    );
                }
                expect_eq!(
                    Ptr::to(&mut 1),
                    loop_count.p(),
                    i32,
                    i32,
                    c"1",
                    c"loop_count",
                    c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
                    66
                );
                Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopEffectEpochComparison".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 23), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestLoopEffectEpochComparisonTest>(TestFactoryImpl::<MaglevGraphBuilderTestLoopEffectEpochComparisonTest>::new_maglev_graph_builder_test_loop_effect_epoch_comparison_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestLoopEffectEpochComparisonTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_LOOP_EFFECT_EPOCH_COMPARISON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestLoopEffectEpochComparisonTestVtable {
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

pub unsafe fn get_unique_node<T: Copy, const N: u16>(graph: Ptr<Graph>) -> Ptr<T> {
    let mut target: Ptr<T> = Ptr::null();
    let range = graph.blocks();
    for block in rt::values(range.begin_mut(), range.end_mut()) {
        let range_2 = block.nodes();
        for node in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            if node.is::<N>() {
                check_null!(target, c"(target) == nullptr");
                target = (*node).cast_mut::<T>();
            }
        }
    }
    check_not_null!(target, c"(target) != nullptr");
    target
}

pub unsafe fn count_nodes<const N: u16>(graph: Ptr<Graph>) -> i32 {
    let mut count: i32 = 0;
    let range = graph.blocks();
    for block in rt::values(range.begin_mut(), range.end_mut()) {
        let range_2 = block.nodes();
        for node in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            if node.is::<N>() {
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

rt::derives!(MaglevGraphBuilderTestTrailingArgumentsRemovalTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestTrailingArgumentsRemovalTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = true;
        *t.p().cast::<bool>().add(1).m() = false;
        let range = initializer_list::<bool>::of(t.p().raw());
        for strict in rt::values(range.begin(), range.end()) {
            let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
            rt::scoped!(string, script = string::new());
            if strict {
                script.add_assign_2(c"'use strict'\n".p());
            }
            script.add_assign_2(c"\n      function f(a, b) { return a + b; }\n      function g(a, b, c, d) { return f(a, b, c, d); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4);\n      (g)\n    ".p());
            let function = TestWithNativeContext::run_js_js_function(self, script.c_str());
            check_eq!(
                strict,
                function.shared().can_only_access_fixed_formal_parameters(),
                c"strict == function->shared()->CanOnlyAccessFixedFormalParameters()"
            );
            rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
            let graph = Graph::make(info.get());
            rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
            rt::object!(
                graph_builder = MaglevGraphBuilder::construct(
                    TestWithNativeContext::isolate(self).as_local_isolate(),
                    info.toplevel_compilation_unit(),
                    graph,
                    Ptr::null()
                )
            );
            check!(graph_builder.build(), c"graph_builder.Build()");
            let func =
                get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
            check_eq!(
                (if strict { 2 } else { 4 }),
                func.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args(),
                c"strict ? 2 : 4 == func->num_args()"
            );
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                callee = func.shared_function_info().object().name().to_c_string(Ptr::null())
            );
            check_eq!(0, strcmp(c"f".as_ptr(), callee.get().raw()), c"0 == strcmp(\"f\", callee.get())");
            Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
        }
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_trailing_arguments_removal_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrailingArgumentsRemoval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 100), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestTrailingArgumentsRemovalTest>(TestFactoryImpl::<MaglevGraphBuilderTestTrailingArgumentsRemovalTest>::new_maglev_graph_builder_test_trailing_arguments_removal_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestTrailingArgumentsRemovalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_TRAILING_ARGUMENTS_REMOVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestTrailingArgumentsRemovalTestVtable {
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
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalTest {
    pub base: MaglevGraphBuilderTest,
}

rt::derives!(MaglevGraphBuilderTestUnusedArgumentsRemovalTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestUnusedArgumentsRemovalTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        rt::scoped!(string, script = string::with_value(c"\n      'use strict'\n      function f(a, b) { return b; }\n      function g(a, b) { return f(a, b); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2);\n      (g)\n    ".p(), rt::zeroed!(allocator<i8>)));
        let function = TestWithNativeContext::run_js_js_function(self, script.c_str());
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                TestWithNativeContext::isolate(self).as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        check!(graph_builder.build(), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        check_eq!(2, func.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args(), c"2 == func->num_args()");
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            callee = func.shared_function_info().object().name().to_c_string(Ptr::null())
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get().raw()), c"0 == strcmp(\"f\", callee.get())");
        // First arg has been eliminated.
        let _cmp = matches!(
            (*func.cast::<VarargsNodeTMixinCallKnownJSFunction>().arg(0).node()).cast_mut::<RootConstant>().index(),
            RootIndex::OptimizedOut
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(0).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedArgumentsRemoval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 133), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalTest>(TestFactoryImpl::<MaglevGraphBuilderTestUnusedArgumentsRemovalTest>::new_maglev_graph_builder_test_unused_arguments_removal_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalTestVtable {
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

/// Regression test for the unused-parameter replacement loop bounding on
/// `sizeof(unused_parameter_bits)` (== 4) instead of the highest set bit. An
/// unused parameter at an index >= 4 must still be replaced by OptimizedOut.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest {
    pub base: MaglevGraphBuilderTest,
}

rt::derives!(MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        // The 6th parameter (index 5) is unused; all others are used.
        rt::scoped!(string, script = string::with_value(c"\n      'use strict'\n      function f(a, b, c, d, e, unused) { return a + b + c + d + e; }\n      function g(a, b, c, d, e, h) { return f(a, b, c, d, e, h); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4, 5, 6);\n      (g)\n    ".p(), rt::zeroed!(allocator<i8>)));
        let function = TestWithNativeContext::run_js_js_function(self, script.c_str());
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                TestWithNativeContext::isolate(self).as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        check!(graph_builder.build(), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        // No trailing arguments to remove: all 6 are formal parameters.
        check_eq!(6, func.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args(), c"6 == func->num_args()");
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            callee = func.shared_function_info().object().name().to_c_string(Ptr::null())
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get().raw()), c"0 == strcmp(\"f\", callee.get())");
        // The unused parameter at index 5 must have been replaced.
        let _cmp = matches!(
            (*func.cast::<VarargsNodeTMixinCallKnownJSFunction>().arg(5).node()).cast_mut::<RootConstant>().index(),
            RootIndex::OptimizedOut
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(5).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_high_index_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedArgumentsRemovalHighIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 166), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest>(TestFactoryImpl::<MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest>::new_maglev_graph_builder_test_unused_arguments_removal_high_index_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_HIGH_INDEX_TEST_VTABLE));
        // Regression test for the unused-parameter replacement loop bounding on
        // `sizeof(unused_parameter_bits)` (== 4) instead of the highest set bit. An
        // unused parameter at an index >= 4 must still be replaced by OptimizedOut.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalHighIndexTestVtable {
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

/// Regression test for the truncation path: when the callee is invoked with more
/// arguments than it has formal parameters, the trailing arguments are dropped
/// and unused parameters (including ones at high indices) must still be replaced
/// by OptimizedOut, without indexing past the truncated argument list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest {
    pub base: MaglevGraphBuilderTest,
}

rt::derives!(MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        // `f` has 5 formal parameters; the 5th (index 4) is unused. It is called with
        // 6 arguments, so the call is truncated down to 5 arguments.
        rt::scoped!(string, script = string::with_value(c"\n      'use strict'\n      function f(a, b, c, d, unused) { return a + b + c + d; }\n      function g(a, b, c, d, e, h) { return f(a, b, c, d, e, h); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4, 5, 6);\n      (g)\n    ".p(), rt::zeroed!(allocator<i8>)));
        let function = TestWithNativeContext::run_js_js_function(self, script.c_str());
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                TestWithNativeContext::isolate(self).as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        check!(graph_builder.build(), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        // The trailing 6th argument has been dropped, leaving the 5 formal params.
        check_eq!(5, func.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args(), c"5 == func->num_args()");
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            callee = func.shared_function_info().object().name().to_c_string(Ptr::null())
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get().raw()), c"0 == strcmp(\"f\", callee.get())");
        // The unused parameter at index 4 must have been replaced.
        let _cmp = matches!(
            (*func.cast::<VarargsNodeTMixinCallKnownJSFunction>().arg(4).node()).cast_mut::<RootConstant>().index(),
            RootIndex::OptimizedOut
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(4).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_with_truncation_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedArgumentsRemovalWithTruncation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 202), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest>(TestFactoryImpl::<MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest>::new_maglev_graph_builder_test_unused_arguments_removal_with_truncation_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_WITH_TRUNCATION_TEST_VTABLE));
        // Regression test for the truncation path: when the callee is invoked with more
        // arguments than it has formal parameters, the trailing arguments are dropped
        // and unused parameters (including ones at high indices) must still be replaced
        // by OptimizedOut, without indexing past the truncated argument list.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalWithTruncationTestVtable {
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

rt::derives!(MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        // `f` has 32 parameters. Only the last one (index 31) is used; all of the
        // first 31 parameters (indices 0..30) are unused, yielding unused-parameter
        // bits of 0x7FFFFFFF. The used parameter at index 31 must NOT be replaced.
        rt::scoped!(string, script = string::with_value(c"\n      'use strict'\n      function f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13,\n                 p14, p15, p16, p17, p18, p19, p20, p21, p22, p23, p24, p25,\n                 p26, p27, p28, p29, p30, p31) {\n        return p31;\n      }\n      function g() {\n        return f(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,\n                 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);\n      }\n      %PrepareFunctionForOptimization(g);\n      g();\n      (g)\n    ".p(), rt::zeroed!(allocator<i8>)));
        let function = TestWithNativeContext::run_js_js_function(self, script.c_str());
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                TestWithNativeContext::isolate(self).as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        check!(graph_builder.build(), c"graph_builder.Build()");
        let func = get_unique_node::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>(graph);
        check_eq!(32, func.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args(), c"32 == func->num_args()");
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            callee = func.shared_function_info().object().name().to_c_string(Ptr::null())
        );
        check_eq!(0, strcmp(c"f".as_ptr(), callee.get().raw()), c"0 == strcmp(\"f\", callee.get())");
        // The used parameter at index 31 must NOT have been replaced.
        let arg31 = func
            .cast::<VarargsNodeTMixinCallKnownJSFunction>()
            .arg(31)
            .node()
            .try_cast_mut::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>();
        check!(
            arg31.is_null() || !matches!(arg31.index(), RootIndex::OptimizedOut),
            c"arg31 == nullptr || arg31->index() != RootIndex::kOptimizedOut"
        );
        // The unused parameter at index 30 must have been replaced.
        let _cmp = matches!(
            (*func.cast::<VarargsNodeTMixinCallKnownJSFunction>().arg(30).node()).cast_mut::<RootConstant>().index(),
            RootIndex::OptimizedOut
        );
        rt::check!(_cmp, v8_fatal, c"func->arg(30).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_unused_arguments_removal_sign_extension_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnusedArgumentsRemovalSignExtension".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 240), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest>(TestFactoryImpl::<MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest>::new_maglev_graph_builder_test_unused_arguments_removal_sign_extension_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_UNUSED_ARGUMENTS_REMOVAL_SIGN_EXTENSION_TEST_VTABLE));
        // Regression test for `unused_parameter_bits` being stored as a 31-bit pattern
        // in a Smi: reading it back used to sign-extend bit 30 into the upper bits.
        // With exactly 31 used-or-tracked parameters where the 31st parameter (index
        // 30) is unused, the sign extension would incorrectly mark the 32nd parameter
        // (index 31) as unused and replace it with OptimizedOut.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestUnusedArgumentsRemovalSignExtensionTestVtable {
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
pub struct MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest {
    pub base: MaglevGraphBuilderTest,
}

rt::derives!(MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        let function = TestWithNativeContext::run_js_js_function(self, c"\n      function f() { return {}; }\n      %PrepareFunctionForOptimization(f);\n      f();\n      (f)\n    ".p());
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        info.broker()
            .attach_local_isolate_for_maglev(info.get(), TestWithNativeContext::isolate(self).as_local_isolate());
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                TestWithNativeContext::isolate(self).as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        check!(graph_builder.build(), c"graph_builder.Build()");
        let object_map = get_unique_node::<StoreMap, { NodeBase::OPCODE_OF_STORE_MAP as u16 }>(graph).map();
        let block = *graph.blocks().back_mut();
        block.nodes().clear();
        graph_builder.set_current_block(block);
        let allocate = move |type_: AllocationType| {
            (*graph_builder.build_inlined_allocation(graph_builder.create_js_object(object_map), type_).value())
                .cast_mut::<InlinedAllocation>()
        };
        let young_1: Ptr<InlinedAllocation> = allocate(AllocationType::Young);
        let young_2: Ptr<InlinedAllocation> = allocate(AllocationType::Young);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<AllocationBlock>, Ptr<AllocationBlock>, ()>(c"young_1->allocation_block()".p(), c"young_2->allocation_block()".p(), Ptr::to(&mut young_1.allocation_block_mut()), Ptr::to(&mut young_2.allocation_block_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(),
                        316,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true!(
            graph_builder.try_elide_write_barrier_for_allocation(
                young_1.base.base.base.base.p(),
                young_2.base.base.base.base.p()
            ),
            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
            c"graph_builder.TryElideWriteBarrierForAllocation(young_1, young_2)",
            318
        );
        let old_1: Ptr<InlinedAllocation> = allocate(AllocationType::Old);
        let old_2: Ptr<InlinedAllocation> = allocate(AllocationType::Old);
        expect_ne!(
            Ptr::to(&mut young_2.allocation_block_mut()),
            Ptr::to(&mut old_1.allocation_block_mut()),
            AllocationBlock,
            c"young_2->allocation_block()",
            c"old_1->allocation_block()",
            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
            322
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<AllocationBlock>, Ptr<AllocationBlock>, ()>(c"old_1->allocation_block()".p(), c"old_2->allocation_block()".p(), Ptr::to(&mut old_1.allocation_block_mut()), Ptr::to(&mut old_2.allocation_block_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(),
                        323,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            graph_builder
                .try_elide_write_barrier_for_allocation(old_1.base.base.base.base.p(), old_2.base.base.base.base.p()),
            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
            c"graph_builder.TryElideWriteBarrierForAllocation(old_1, old_2)",
            324
        );
        graph_builder.flush_nodes_to_block();
        let mut store_map_count: i32 = 0;
        let range = block.nodes();
        for node in rt::values(range.begin_mut(), range.end_mut()) {
            let store_map = node.try_cast_mut::<StoreMap, { NodeBase::OPCODE_OF_STORE_MAP as u16 }>();
            if !store_map.is_null() {
                store_map_count = store_map_count.wrapping_add(1);
                expect_eq_2!(
                    Ptr::to(
                        &mut (store_map.value_input_mut().node() == young_1.base.base.base.base.p()
                            || store_map.value_input_mut().node() == young_2.base.base.base.base.p())
                    ),
                    Ptr::to(&mut store_map.no_write_barrier()),
                    bool,
                    bool,
                    c"store_map->ValueInput().node() == young_1 || store_map->ValueInput().node() == young_2",
                    c"store_map->NoWriteBarrier()",
                    c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
                    333
                );
            }
        }
        expect_eq!(
            Ptr::to(&mut 4),
            store_map_count.p(),
            i32,
            i32,
            c"4",
            c"store_map_count",
            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc",
            336
        );
        info.broker().detach_local_isolate_for_maglev(info.get());
    }
}

pub static MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_old_inlined_allocation_folding_and_write_barriers_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"OldInlinedAllocationFoldingAndWriteBarriers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 283)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 283), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 283), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest>(TestFactoryImpl::<MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest>::new_maglev_graph_builder_test_old_inlined_allocation_folding_and_write_barriers_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MAGLEV_GRAPH_BUILDER_TEST_OLD_INLINED_ALLOCATION_FOLDING_AND_WRITE_BARRIERS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestOldInlinedAllocationFoldingAndWriteBarriersTestVtable {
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
pub struct MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest {
    pub base: MaglevGraphBuilderTest,
}

rt::derives!(MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest, base: MaglevGraphBuilderTest);

impl MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        rt::object!(
            non_eager_inlining = FlagScope::<bool>::construct(V8_FLAGS.p().maglev_non_eager_inlining.p(), false)
        );
        let build_graph_for = move |script: Ptr<i8>| -> PairMaglevCompilationInfo {
            let function = TestWithNativeContext::run_js_js_function(self, script);
            rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
            info.broker()
                .attach_local_isolate_for_maglev(info.get(), TestWithNativeContext::isolate(self).as_local_isolate());
            let mut graph = Graph::make(info.get());
            rt::object!(
                graph_builder = MaglevGraphBuilder::construct(
                    TestWithNativeContext::isolate(self).as_local_isolate(),
                    info.toplevel_compilation_unit(),
                    graph,
                    Ptr::null()
                )
            );
            check!(graph_builder.build(), c"graph_builder.Build()");
            info.broker().detach_local_isolate_for_maglev(info.get());
            make_pair::<
                unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>,
                Ptr<Ptr<Graph>>,
                _,
                _,
                unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>,
                Ptr<Graph>,
            >(info.p(), graph.p())
        };
        {
            let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
            rt::scoped!(PairMaglevCompilationInfo, parts = build_graph_for(c"\n      class A {}\n      class B {}\n      class Base1 {\n        constructor(ctor) { return new ctor(); }\n      }\n      function f1(ctor) { return new Base1(ctor); }\n      %PrepareFunctionForOptimization(Base1);\n      %PrepareFunctionForOptimization(f1);\n      f1(A);\n      f1(B);\n      (f1)\n    ".p()));
            let mut graph = parts.second.p();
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
            let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
            rt::scoped!(PairMaglevCompilationInfo, parts = build_graph_for(c"\n      class Base2 {\n        constructor(ctor, arr) { return new ctor(...arr); }\n      }\n      function f2(ctor, arr) { return new Base2(ctor, arr); }\n      %PrepareFunctionForOptimization(Base2);\n      %PrepareFunctionForOptimization(f2);\n      f2(A, [1]);\n      f2(B, [1, 2]);\n      (f2)\n    ".p()));
            let mut graph = parts.second.p();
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
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        rt::scoped!(PairMaglevCompilationInfo, parts = build_graph_for(c"\n      class Base3 {\n        constructor(ctor, args) { return new ctor(...args); }\n      }\n      function f3(ctor, ...args) { return new Base3(ctor, args); }\n      %PrepareFunctionForOptimization(Base3);\n      %PrepareFunctionForOptimization(f3);\n      f3(A, 1);\n      f3(B, 1, 2);\n      (f3)\n    ".p()));
        let mut graph = parts.second.p();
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

pub static MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_builder_test_construct_nodes_have_js_receiver_static_type_test_test_info() {
    *MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructNodesHaveJSReceiverStaticType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 340)).0), get_type_id_maglev_graph_builder_test(), SuiteApiResolver::<MaglevGraphBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 340), SuiteApiResolver::<MaglevGraphBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".p(), 340), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest>(TestFactoryImpl::<MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest>::new_maglev_graph_builder_test_construct_nodes_have_js_receiver_static_type_test())).0).release().cast())
    };
}

impl MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_BUILDER_TEST_CONSTRUCT_NODES_HAVE_JS_RECEIVER_STATIC_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphBuilderTestConstructNodesHaveJSReceiverStaticTypeTestVtable {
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
