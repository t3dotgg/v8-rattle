// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-builder-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{AllocationType, allocation_type};
use crate::src::compiler::heap_refs::{MapRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_MaglevCompilationInfo, unique_ptr_PersistentHandles};
use crate::src::copies::lib::initializer_list::initializer_list_bool;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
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
    CallKnownJSFunction, InlinedAllocation, NodeBase, RootConstant, StoreMap, VarargsNodeTMixin_4_a083,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::roots::roots::root_index;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone_containers::{internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Node_ptr_61005};
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9f94_39f94, make_unique_061e, make_unique_134d, make_unique_443d, make_unique_4ecc,
    make_unique_4fa9, make_unique_cb39, make_unique_cf8e, make_unique_fab2, unique_ptr_010a, unique_ptr_7314,
    unique_ptr_7411, unique_ptr_a9e0, unique_ptr_af78, unique_ptr_b8c2, unique_ptr_f665,
};
use crate::test_::unittests::copies::lib::__utility::pair::{get_0_c04c, get_1_1c9f, make_pair_9688, pair_70c2};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_RootIndex_RootIndex;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_b70a;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MaglevGraphBuilderTest, SuiteApiResolver_MaglevGraphBuilderTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest),
    pub Setup: unsafe fn(*mut MaglevGraphBuilderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_VTABLE: rt::Const<(rt::VTable<MaglevGraphBuilderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevGraphBuilderTest_vtable {
            destroy: MaglevGraphBuilderTest::dtor,
            delete: |p0| unsafe {
                MaglevGraphBuilderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MaglevGraphBuilderTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const MaglevGraphBuilderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_LoopEffectEpochComparison_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_LoopEffectEpochComparison_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_LoopEffectEpochComparison_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_LoopEffectEpochComparison_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_LoopEffectEpochComparison_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_LoopEffectEpochComparison_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphBuilderTest_LoopEffectEpochComparison_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_vtable {
        destroy: MaglevGraphBuilderTest_LoopEffectEpochComparison_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_LoopEffectEpochComparison_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_LoopEffectEpochComparison_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_LoopEffectEpochComparison_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        let mut non_eager_inlining = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut non_eager_inlining, &raw mut (*v8_flags.p()).maglev_non_eager_inlining, true);
        let _non_eager_inlining = rt::guard(&raw mut non_eager_inlining);
        let mut optimistic_loops = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut optimistic_loops, &raw mut (*v8_flags.p()).maglev_optimistic_peeled_loops, true);
        let _optimistic_loops = rt::guard(&raw mut optimistic_loops);
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for peeling in rt::values(range_1.begin(), range_1.end()) {
                let mut loop_peeling = rt::room!(FlagScope_bool);
                FlagScope_bool::ctor(&raw mut loop_peeling, &raw mut (*v8_flags.p()).maglev_loop_peeling, peeling);
                let _loop_peeling = rt::guard(&raw mut loop_peeling);
                {
                    let mut t_2 = rt::room!([bool; 2]);
                    *(&raw mut t_2 as *mut bool) = false;
                    *(&raw mut t_2 as *mut bool).add(1) = true;
                    let range_2 = initializer_list_bool { __begin_: &raw mut t_2 as *const bool, __size_: 2 };
                    for has_effects in rt::values(range_2.begin(), range_2.end()) {
                        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(
                            this as *const TestWithNativeContext,
                        )));
                        let mut script = rt::room!(string);
                        string::ctor_0(&raw mut script, c"\n        function f(object, n) {\n          let result = 0;\n          for (let i = 0; i < n; ++i) {\n            result += i;\n      ".as_ptr(), rt::zeroed!(allocator_i8));
                        let _script = rt::guard(&raw mut script);
                        if has_effects {
                            string::op_add_assign_i8_ptr(&raw mut script, c"object.x = i;".as_ptr());
                        }
                        string::op_add_assign_i8_ptr(&raw mut script, c"\n          }\n          return result;\n        }\n        %PrepareFunctionForOptimization(f);\n        f({x: 0}, 10);\n        (f)\n      ".as_ptr());
                        let function = TestWithNativeContext::RunJS_JSFunction(
                            this as *mut TestWithNativeContext,
                            string::c_str(&raw const script),
                        );
                        let mut info = MaglevCompilationInfo::New(
                            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                            function,
                            BytecodeOffset::None_(),
                        );
                        let _info = rt::guard(&raw mut info);
                        MaglevCompilationInfo::set_graph_labeller(
                            info.op_arrow(),
                            rt::new_at(
                                rt::operator_new(size_of::<MaglevGraphLabeller>()) as *mut MaglevGraphLabeller,
                                MaglevGraphLabeller::new(),
                            ),
                        );
                        let mut graph_labeller_scope = rt::room!(MaglevGraphLabellerScope);
                        MaglevGraphLabellerScope::ctor(
                            &raw mut graph_labeller_scope,
                            MaglevCompilationInfo::graph_labeller(info.op_arrow()),
                        );
                        let _graph_labeller_scope = rt::guard(&raw mut graph_labeller_scope);
                        let graph = Graph::New(info.get());
                        let mut persistent_scope = rt::room!(PersistentHandlesScope);
                        PersistentHandlesScope::ctor(
                            &raw mut persistent_scope,
                            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        );
                        let _persistent_scope = rt::guard(&raw mut persistent_scope);
                        rt::large!(graph_builder, MaglevGraphBuilder);
                        MaglevGraphBuilder::ctor(
                            graph_builder,
                            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(
                                this as *const TestWithNativeContext,
                            )),
                            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
                            graph,
                            std::ptr::null_mut::<MaglevCallerDetails>(),
                        );
                        let _graph_builder = rt::guard(graph_builder);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_7, string);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = t_4.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_6.p(),
                                        TestPartResult::kFatalFailure,
                                        string_view {
                                            __data_: c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc"
                                                .as_ptr(),
                                            __size_: 60,
                                        },
                                        58,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_7.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"graph_builder.Build()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_7.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                                return;
                            }
                        }
                        let mut loop_count: i32 = 0;
                        let range_3: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
                        for block in rt::values(
                            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_3),
                            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_3),
                        ) {
                            if !BasicBlock::is_loop(block) {
                                continue;
                            }
                            loop_count = loop_count.wrapping_add(1);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_bool_bool(
                                    &raw mut gtest_ar,
                                    c"has_effects".as_ptr(),
                                    c"block->state()->AsLoopHeader()->loop_has_effects()".as_ptr(),
                                    &raw const has_effects,
                                    &LoopMergePointInterpreterFrameState::loop_has_effects(
                                        MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(block)),
                                    ),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                                            64,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"1".as_ptr(),
                                c"loop_count".as_ptr(),
                                &1,
                                &raw const loop_count,
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                                        66,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
                                }
                            }
                        }
                        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
                            as *mut unique_ptr_PersistentHandles;
                    }
                }
            }
        }
    }
}

pub static MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_test_info_() {
    *MaglevGraphBuilderTest_LoopEffectEpochComparison_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f665);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopEffectEpochComparison".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_f665::release({
                *t_4.p() = make_unique_cf8e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_LoopEffectEpochComparison_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

pub unsafe fn getUniqueNode_CallKnownJSFunction(graph: *mut Graph) -> *mut CallKnownJSFunction {
    let mut target: *mut CallKnownJSFunction = std::ptr::null_mut::<CallKnownJSFunction>();
    let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
    ) {
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if NodeBase::Is_CallKnownJSFunction(node as *const NodeBase) {
                rt::check!(target.is_null(), V8_Fatal, c"(target) == nullptr");
                target = NodeBase::Cast_CallKnownJSFunction(node as *mut NodeBase);
            }
        }
    }
    rt::check!(!target.is_null(), V8_Fatal, c"(target) != nullptr");
    target
}

pub unsafe fn getUniqueNode_StoreMap(graph: *mut Graph) -> *mut StoreMap {
    let mut target: *mut StoreMap = std::ptr::null_mut::<StoreMap>();
    let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
    ) {
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if NodeBase::Is_StoreMap(node as *const NodeBase) {
                rt::check!(target.is_null(), V8_Fatal, c"(target) == nullptr");
                target = NodeBase::Cast_StoreMap(node as *mut NodeBase);
            }
        }
    }
    rt::check!(!target.is_null(), V8_Fatal, c"(target) != nullptr");
    target
}

pub unsafe fn countNodes_CheckConstructResult(graph: *mut Graph) -> i32 {
    let mut count: i32 = 0;
    let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
    ) {
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if NodeBase::Is_CheckConstructResult(node as *const NodeBase) {
                count = count.wrapping_add(1);
            }
        }
    }
    count
}

pub unsafe fn countNodes_Construct(graph: *mut Graph) -> i32 {
    let mut count: i32 = 0;
    let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
    ) {
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if NodeBase::Is_Construct(node as *const NodeBase) {
                count = count.wrapping_add(1);
            }
        }
    }
    count
}

pub unsafe fn countNodes_ConstructForwardVarargs(graph: *mut Graph) -> i32 {
    let mut count: i32 = 0;
    let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
    ) {
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if NodeBase::Is_ConstructForwardVarargs(node as *const NodeBase) {
                count = count.wrapping_add(1);
            }
        }
    }
    count
}

pub unsafe fn countNodes_ConstructWithSpread(graph: *mut Graph) -> i32 {
    let mut count: i32 = 0;
    let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
    ) {
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if NodeBase::Is_ConstructWithSpread(node as *const NodeBase) {
                count = count.wrapping_add(1);
            }
        }
    }
    count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test),
    pub Setup:
        unsafe fn(*mut MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_vtable {
        destroy: MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = true;
            *(&raw mut t_1 as *mut bool).add(1) = false;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for strict in rt::values(range_1.begin(), range_1.end()) {
                let _scope =
                    rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
                let mut script = rt::room!(string);
                string::ctor(&raw mut script);
                let _script = rt::guard(&raw mut script);
                if strict {
                    string::op_add_assign_i8_ptr(&raw mut script, c"'use strict'\n".as_ptr());
                }
                string::op_add_assign_i8_ptr(&raw mut script, c"\n      function f(a, b) { return a + b; }\n      function g(a, b, c, d) { return f(a, b, c, d); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4);\n      (g)\n    ".as_ptr());
                let function = TestWithNativeContext::RunJS_JSFunction(
                    this as *mut TestWithNativeContext,
                    string::c_str(&raw const script),
                );
                let _cmp = CmpEQImpl_bool_bool(
                    strict,
                    SharedFunctionInfo::CanOnlyAccessFixedFormalParameters(
                        JSFunction::shared(function.op_arrow().op_arrow()).op_arrow(),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"strict == function->shared()->CanOnlyAccessFixedFormalParameters()");
                let mut info = MaglevCompilationInfo::New(
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                    function,
                    BytecodeOffset::None_(),
                );
                let _info = rt::guard(&raw mut info);
                let graph = Graph::New(info.get());
                let mut persistent_scope = rt::room!(PersistentHandlesScope);
                PersistentHandlesScope::ctor(
                    &raw mut persistent_scope,
                    TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                );
                let _persistent_scope = rt::guard(&raw mut persistent_scope);
                rt::large!(graph_builder, MaglevGraphBuilder);
                MaglevGraphBuilder::ctor(
                    graph_builder,
                    Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
                    MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
                    graph,
                    std::ptr::null_mut::<MaglevCallerDetails>(),
                );
                let _graph_builder = rt::guard(graph_builder);
                rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
                let func = getUniqueNode_CallKnownJSFunction(graph);
                let _cmp = CmpEQImpl_i32_i32(
                    if strict { 2 } else { 4 },
                    VarargsNodeTMixin_4_a083::num_args(func as *const VarargsNodeTMixin_4_a083),
                );
                rt::check!(_cmp, V8_Fatal, c"strict ? 2 : 4 == func->num_args()");
                let mut callee = String_::ToCString(
                    SharedFunctionInfo::Name(
                        SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func))
                            .op_arrow()
                            .op_arrow(),
                    )
                    .op_arrow(),
                    std::ptr::null_mut::<usize>(),
                );
                let _callee = rt::guard(&raw mut callee);
                let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"f".as_ptr(), callee.get()));
                rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"f\", callee.get())");
                &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
                    as *mut unique_ptr_PersistentHandles;
            }
        }
    }
}

pub static MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_test_info_() {
    *MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a9e0);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrailingArgumentsRemoval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_a9e0::release({
                *t_4.p() = make_unique_fab2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_TrailingArgumentsRemoval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test),
    pub Setup:
        unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_vtable {
        destroy: MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let mut script = rt::room!(string);
        string::ctor_0(&raw mut script, c"\n      'use strict'\n      function f(a, b) { return b; }\n      function g(a, b) { return f(a, b); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2);\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator_i8));
        let _script = rt::guard(&raw mut script);
        let function = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            string::c_str(&raw const script),
        );
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
        let func = getUniqueNode_CallKnownJSFunction(graph);
        let _cmp = CmpEQImpl_i32_i32(2, VarargsNodeTMixin_4_a083::num_args(func as *const VarargsNodeTMixin_4_a083));
        rt::check!(_cmp, V8_Fatal, c"2 == func->num_args()");
        let mut callee = String_::ToCString(
            SharedFunctionInfo::Name(
                SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).op_arrow().op_arrow(),
            )
            .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _callee = rt::guard(&raw mut callee);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"f".as_ptr(), callee.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"f\", callee.get())");
        let _cmp = CmpEQImpl_RootIndex_RootIndex(
            RootConstant::index(NodeBase::Cast_RootConstant(
                &raw mut (*VarargsNodeTMixin_4_a083::arg(func as *mut VarargsNodeTMixin_4_a083, 0).node()).base.base,
            )),
            root_index::kOptimizedOut,
        );
        rt::check!(_cmp, V8_Fatal, c"func->arg(0).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_test_info_() {
    *MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b8c2);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedArgumentsRemoval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                133,
            ),
            unique_ptr_b8c2::release({
                *t_4.p() = make_unique_cb39();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_UnusedArgumentsRemoval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_vtable {
        destroy: MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        // The 6th parameter (index 5) is unused; all others are used.
        let mut script = rt::room!(string);
        string::ctor_0(&raw mut script, c"\n      'use strict'\n      function f(a, b, c, d, e, unused) { return a + b + c + d + e; }\n      function g(a, b, c, d, e, h) { return f(a, b, c, d, e, h); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4, 5, 6);\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator_i8));
        let _script = rt::guard(&raw mut script);
        let function = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            string::c_str(&raw const script),
        );
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
        let func = getUniqueNode_CallKnownJSFunction(graph);
        let _cmp = CmpEQImpl_i32_i32(6, VarargsNodeTMixin_4_a083::num_args(func as *const VarargsNodeTMixin_4_a083));
        rt::check!(_cmp, V8_Fatal, c"6 == func->num_args()");
        let mut callee = String_::ToCString(
            SharedFunctionInfo::Name(
                SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).op_arrow().op_arrow(),
            )
            .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _callee = rt::guard(&raw mut callee);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"f".as_ptr(), callee.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"f\", callee.get())");
        let _cmp = CmpEQImpl_RootIndex_RootIndex(
            RootConstant::index(NodeBase::Cast_RootConstant(
                &raw mut (*VarargsNodeTMixin_4_a083::arg(func as *mut VarargsNodeTMixin_4_a083, 5).node()).base.base,
            )),
            root_index::kOptimizedOut,
        );
        rt::check!(_cmp, V8_Fatal, c"func->arg(5).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_test_info_() {
    *MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9f94_39f94);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedArgumentsRemovalHighIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                166,
            ),
            __Cr_unique_ptr_9f94_39f94::release({
                *t_4.p() = make_unique_443d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_UnusedArgumentsRemovalHighIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_vtable {
        destroy: MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        // `f` has 5 formal parameters; the 5th (index 4) is unused. It is called with
        // 6 arguments, so the call is truncated down to 5 arguments.
        let mut script = rt::room!(string);
        string::ctor_0(&raw mut script, c"\n      'use strict'\n      function f(a, b, c, d, unused) { return a + b + c + d; }\n      function g(a, b, c, d, e, h) { return f(a, b, c, d, e, h); }\n      %PrepareFunctionForOptimization(g);\n      g(1, 2, 3, 4, 5, 6);\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator_i8));
        let _script = rt::guard(&raw mut script);
        let function = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            string::c_str(&raw const script),
        );
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
        let func = getUniqueNode_CallKnownJSFunction(graph);
        let _cmp = CmpEQImpl_i32_i32(5, VarargsNodeTMixin_4_a083::num_args(func as *const VarargsNodeTMixin_4_a083));
        rt::check!(_cmp, V8_Fatal, c"5 == func->num_args()");
        let mut callee = String_::ToCString(
            SharedFunctionInfo::Name(
                SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).op_arrow().op_arrow(),
            )
            .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _callee = rt::guard(&raw mut callee);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"f".as_ptr(), callee.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"f\", callee.get())");
        let _cmp = CmpEQImpl_RootIndex_RootIndex(
            RootConstant::index(NodeBase::Cast_RootConstant(
                &raw mut (*VarargsNodeTMixin_4_a083::arg(func as *mut VarargsNodeTMixin_4_a083, 4).node()).base.base,
            )),
            root_index::kOptimizedOut,
        );
        rt::check!(_cmp, V8_Fatal, c"func->arg(4).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_test_info_() {
    *MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_010a);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedArgumentsRemovalWithTruncation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                202,
            ),
            unique_ptr_010a::release({
                *t_4.p() = make_unique_4fa9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_UnusedArgumentsRemovalWithTruncation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_vtable {
        destroy: MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        // `f` has 32 parameters. Only the last one (index 31) is used; all of the
        // first 31 parameters (indices 0..30) are unused, yielding unused-parameter
        // bits of 0x7FFFFFFF. The used parameter at index 31 must NOT be replaced.
        let mut script = rt::room!(string);
        string::ctor_0(&raw mut script, c"\n      'use strict'\n      function f(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13,\n                 p14, p15, p16, p17, p18, p19, p20, p21, p22, p23, p24, p25,\n                 p26, p27, p28, p29, p30, p31) {\n        return p31;\n      }\n      function g() {\n        return f(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,\n                 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);\n      }\n      %PrepareFunctionForOptimization(g);\n      g();\n      (g)\n    ".as_ptr(), rt::zeroed!(allocator_i8));
        let _script = rt::guard(&raw mut script);
        let function = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            string::c_str(&raw const script),
        );
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
        let func = getUniqueNode_CallKnownJSFunction(graph);
        let _cmp = CmpEQImpl_i32_i32(32, VarargsNodeTMixin_4_a083::num_args(func as *const VarargsNodeTMixin_4_a083));
        rt::check!(_cmp, V8_Fatal, c"32 == func->num_args()");
        let mut callee = String_::ToCString(
            SharedFunctionInfo::Name(
                SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(func)).op_arrow().op_arrow(),
            )
            .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _callee = rt::guard(&raw mut callee);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"f".as_ptr(), callee.get()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"f\", callee.get())");
        // The used parameter at index 31 must NOT have been replaced.
        let arg31 = NodeBase::TryCast_RootConstant(
            &raw mut (*VarargsNodeTMixin_4_a083::arg(func as *mut VarargsNodeTMixin_4_a083, 31).node()).base.base,
        );
        rt::check!(
            arg31.is_null() || RootConstant::index(arg31) != root_index::kOptimizedOut,
            V8_Fatal,
            c"arg31 == nullptr || arg31->index() != RootIndex::kOptimizedOut"
        );
        let _cmp = CmpEQImpl_RootIndex_RootIndex(
            RootConstant::index(NodeBase::Cast_RootConstant(
                &raw mut (*VarargsNodeTMixin_4_a083::arg(func as *mut VarargsNodeTMixin_4_a083, 30).node()).base.base,
            )),
            root_index::kOptimizedOut,
        );
        rt::check!(_cmp, V8_Fatal, c"func->arg(30).node()->Cast<RootConstant>()->index() == RootIndex::kOptimizedOut");
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }
}

pub static MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_test_info_() {
    *MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7411);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnusedArgumentsRemovalSignExtension".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                240,
            ),
            unique_ptr_7411::release({
                *t_4.p() = make_unique_4ecc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_UnusedArgumentsRemovalSignExtension_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_vtable {
        destroy: MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, c"\n      function f() { return {}; }\n      %PrepareFunctionForOptimization(f);\n      f();\n      (f)\n    ".as_ptr());
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        JSHeapBroker::AttachLocalIsolateForMaglev(
            MaglevCompilationInfo::broker(info.op_arrow()),
            info.get(),
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
        );
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
        let mut object_map = StoreMap::map(getUniqueNode_StoreMap(graph));
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::back(Graph::blocks(graph));
        internal_ZoneVector_Node_ptr_61005::clear(BasicBlock::nodes(block));
        MaglevGraphBuilder::set_current_block(graph_builder, block);
        let allocate = MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda {
            graph_builder,
            object_map: &raw mut object_map,
        };
        let young_1 = MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda::call(
            &raw const allocate,
            allocation_type::kYoung,
        );
        let young_2 = MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda::call(
            &raw const allocate,
            allocation_type::kYoung,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_a526(
                &raw mut gtest_ar,
                c"young_1->allocation_block()".as_ptr(),
                c"young_2->allocation_block()".as_ptr(),
                &InlinedAllocation::allocation_block(young_1),
                &InlinedAllocation::allocation_block(young_2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::TryElideWriteBarrierForAllocation(
                    graph_builder,
                    &raw mut (*young_1).base.base.base.base,
                    &raw mut (*young_2).base.base.base.base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        318,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.TryElideWriteBarrierForAllocation(young_1, young_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let old_1 = MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda::call(
            &raw const allocate,
            allocation_type::kOld,
        );
        let old_2 = MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda::call(
            &raw const allocate,
            allocation_type::kOld,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_b70a(
                &raw mut gtest_ar,
                c"young_2->allocation_block()".as_ptr(),
                c"old_1->allocation_block()".as_ptr(),
                &InlinedAllocation::allocation_block(young_2),
                &InlinedAllocation::allocation_block(old_1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_a526(
                &raw mut gtest_ar,
                c"old_1->allocation_block()".as_ptr(),
                c"old_2->allocation_block()".as_ptr(),
                &InlinedAllocation::allocation_block(old_1),
                &InlinedAllocation::allocation_block(old_2),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::TryElideWriteBarrierForAllocation(
                    graph_builder,
                    &raw mut (*old_1).base.base.base.base,
                    &raw mut (*old_2).base.base.base.base,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        324,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.TryElideWriteBarrierForAllocation(old_1, old_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        MaglevGraphBuilder::FlushNodesToBlock(graph_builder);
        let mut store_map_count: i32 = 0;
        let range_1: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_1),
            internal_ZoneVector_Node_ptr_61005::end(range_1),
        ) {
            let store_map = NodeBase::TryCast_StoreMap(node as *mut NodeBase);
            if !store_map.is_null() {
                store_map_count = store_map_count.wrapping_add(1);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"store_map->ValueInput().node() == young_1 || store_map->ValueInput().node() == young_2"
                            .as_ptr(),
                        c"store_map->NoWriteBarrier()".as_ptr(),
                        &(StoreMap::ValueInput(store_map).node() == &raw mut (*young_1).base.base.base.base
                            || StoreMap::ValueInput(store_map).node() == &raw mut (*young_2).base.base.base.base),
                        &StoreMap::NoWriteBarrier(store_map),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_18, Message);
                            rt::temp!(t_20, AssertHelper);
                            Message::ctor(t_18.p());
                            let a_19 = t_18.live() as *const Message;
                            AssertHelper::ctor(
                                t_20.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                                333,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_20.live(), a_19);
                        }
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"store_map_count".as_ptr(),
                &4,
                &raw const store_map_count,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        JSHeapBroker::DetachLocalIsolateForMaglev(MaglevCompilationInfo::broker(info.op_arrow()), info.get());
    }
}

pub static MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_test_info_() {
    *MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af78);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OldInlinedAllocationFoldingAndWriteBarriers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_af78::release({
                *t_4.p() = make_unique_061e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda {
    pub graph_builder: *mut MaglevGraphBuilder,
    pub object_map: *mut MapRef,
}

impl MaglevGraphBuilderTest_OldInlinedAllocationFoldingAndWriteBarriers_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: AllocationType) -> *mut InlinedAllocation {
        NodeBase::Cast_InlinedAllocation(
            &raw mut (*MaglevGraphBuilder::BuildInlinedAllocation(
                (*this).graph_builder,
                MaglevGraphBuilder::CreateJSObject((*this).graph_builder, *(*this).object_map),
                type_,
            )
            .base
            .value())
            .base
            .base,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test {
    pub base: MaglevGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test),
    pub delete: unsafe fn(*mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_vtable {
        destroy: MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphBuilderTest::ctor(this as *mut MaglevGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        let mut non_eager_inlining = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut non_eager_inlining, &raw mut (*v8_flags.p()).maglev_non_eager_inlining, false);
        let _non_eager_inlining = rt::guard(&raw mut non_eager_inlining);
        let BuildGraphFor =
            MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_TestBody_Lambda { this_: this };
        {
            let _scope =
                rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
            let mut parts = MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_TestBody_Lambda::call(&raw const BuildGraphFor, c"\n      class A {}\n      class B {}\n      class Base1 {\n        constructor(ctor) { return new ctor(); }\n      }\n      function f1(ctor) { return new Base1(ctor); }\n      %PrepareFunctionForOptimization(Base1);\n      %PrepareFunctionForOptimization(f1);\n      f1(A);\n      f1(B);\n      (f1)\n    ".as_ptr());
            let unused_ = rt::guard(&raw mut parts);
            let info: *mut unique_ptr_MaglevCompilationInfo = get_0_c04c(&raw mut parts);
            let graph: *mut *mut Graph = get_1_1c9f(&raw mut parts);
            let _cmp = CmpEQImpl_i32_i32(1, countNodes_Construct(*graph));
            rt::check!(_cmp, V8_Fatal, c"1 == countNodes<Construct>(graph)");
            let _cmp = CmpEQImpl_i32_i32(0, countNodes_CheckConstructResult(*graph));
            rt::check!(_cmp, V8_Fatal, c"0 == countNodes<CheckConstructResult>(graph)");
        }
        {
            let _scope_2 =
                rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
            let mut parts_2 = MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_TestBody_Lambda::call(&raw const BuildGraphFor, c"\n      class Base2 {\n        constructor(ctor, arr) { return new ctor(...arr); }\n      }\n      function f2(ctor, arr) { return new Base2(ctor, arr); }\n      %PrepareFunctionForOptimization(Base2);\n      %PrepareFunctionForOptimization(f2);\n      f2(A, [1]);\n      f2(B, [1, 2]);\n      (f2)\n    ".as_ptr());
            let __2 = rt::guard(&raw mut parts_2);
            let info: *mut unique_ptr_MaglevCompilationInfo = get_0_c04c(&raw mut parts_2);
            let graph: *mut *mut Graph = get_1_1c9f(&raw mut parts_2);
            let _cmp = CmpEQImpl_i32_i32(1, countNodes_ConstructWithSpread(*graph));
            rt::check!(_cmp, V8_Fatal, c"1 == countNodes<ConstructWithSpread>(graph)");
            let _cmp = CmpEQImpl_i32_i32(0, countNodes_CheckConstructResult(*graph));
            rt::check!(_cmp, V8_Fatal, c"0 == countNodes<CheckConstructResult>(graph)");
        }
        {
            let _scope_3 =
                rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
            let mut parts_3 = MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_TestBody_Lambda::call(&raw const BuildGraphFor, c"\n      class Base3 {\n        constructor(ctor, args) { return new ctor(...args); }\n      }\n      function f3(ctor, ...args) { return new Base3(ctor, args); }\n      %PrepareFunctionForOptimization(Base3);\n      %PrepareFunctionForOptimization(f3);\n      f3(A, 1);\n      f3(B, 1, 2);\n      (f3)\n    ".as_ptr());
            let __3 = rt::guard(&raw mut parts_3);
            let info: *mut unique_ptr_MaglevCompilationInfo = get_0_c04c(&raw mut parts_3);
            let graph: *mut *mut Graph = get_1_1c9f(&raw mut parts_3);
            let _cmp = CmpEQImpl_i32_i32(1, countNodes_ConstructForwardVarargs(*graph));
            rt::check!(_cmp, V8_Fatal, c"1 == countNodes<ConstructForwardVarargs>(graph)");
            let _cmp = CmpEQImpl_i32_i32(0, countNodes_CheckConstructResult(*graph));
            rt::check!(_cmp, V8_Fatal, c"0 == countNodes<CheckConstructResult>(graph)");
        }
    }
}

pub static MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_test_info_() {
    *MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7314);
        string::ctor_0(t_1.p(), c"MaglevGraphBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructNodesHaveJSReceiverStaticType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphBuilderTest(),
            SuiteApiResolver_MaglevGraphBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver_MaglevGraphBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-builder-unittest.cc".as_ptr(),
                340,
            ),
            unique_ptr_7314::release({
                *t_4.p() = make_unique_134d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphBuilderTest::dtor(this as *mut MaglevGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_TestBody_Lambda {
    pub this_: *mut MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test,
}

impl MaglevGraphBuilderTest_ConstructNodesHaveJSReceiverStaticType_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, script: *const i8) -> pair_70c2 {
        let function = TestWithNativeContext::RunJS_JSFunction((*this).this_ as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        JSHeapBroker::AttachLocalIsolateForMaglev(
            MaglevCompilationInfo::broker(info.op_arrow()),
            info.get(),
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext)),
        );
        let mut graph = Graph::New(info.get());
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate((*this).this_ as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        rt::check!(MaglevGraphBuilder::Build(graph_builder), V8_Fatal, c"graph_builder.Build()");
        JSHeapBroker::DetachLocalIsolateForMaglev(MaglevCompilationInfo::broker(info.op_arrow()), info.get());
        make_pair_9688(&raw mut info, &raw mut graph)
    }
}
