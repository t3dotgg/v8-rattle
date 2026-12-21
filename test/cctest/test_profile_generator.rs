// Copyright 2010 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// Tests of profiles generator and utilities.
//
// From test/cctest/test-profile-generator.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_context::ContextScope;
use crate::include::v8_embedder_state_scope::embedder_state_tag;
use crate::include::v8_function::Function;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_profiler::{
    CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSource, CpuProfilingLoggingMode, CpuProfilingMode,
    CpuProfilingNamingMode, CpuProfilingOptions, CpuProfilingResult, CpuProfilingStatus, DiscardedSamplesDelegate,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    allocator, default_delete, make_unique, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::span::span;
use crate::lib::vector::{ProfileStackTrace, VectorTask, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_2, check_eq, check_eq_2, check_gt_2, check_ne, cmp_eq_impl_ptrrtcvoid, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::snprintf;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryCodeType, CodeEntryStorage, CpuProfilesCollection, EMPTY_RESOURCE_NAME,
    InstructionStreamMap, LineAndColumn, ProfileNode, ProfileTree,
};
use crate::src::profiler::symbolizer::{SymbolizedSample, Symbolizer};
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::cctest::cctest::{
    CcTest, CcTestExtensionId, LocalContext, TestPlatform, compile_run_str, v8_compile, v8_str,
};
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_usize;
use crate::test_::cctest::profiler_extension::{LAST_PROFILE, ProfilerExtension};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn test_profile_node_find_or_add_child() {
    CcTest::initialize_vm();
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    let node = tree.root();
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            c"aaa".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node1 = node.find_or_add_child(
        entry1.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node1, c"childNode1");
    check_eq!(
        child_node1,
        node.find_or_add_child(
            entry1.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})"
    );
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            c"bbb".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node2 = node.find_or_add_child(
        entry2.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node2, c"childNode2");
    check_ne!(child_node1, child_node2, c"childNode1 != childNode2");
    check_eq!(
        child_node1,
        node.find_or_add_child(
            entry1.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})"
    );
    check_eq!(
        child_node2,
        node.find_or_add_child(
            entry2.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode2 == node->FindOrAddChild(&entry2, LineAndColumn{})"
    );
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            c"ccc".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node3 = node.find_or_add_child(
        entry3.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node3, c"childNode3");
    check_ne!(child_node1, child_node3, c"childNode1 != childNode3");
    check_ne!(child_node2, child_node3, c"childNode2 != childNode3");
    check_eq!(
        child_node1,
        node.find_or_add_child(
            entry1.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})"
    );
    check_eq!(
        child_node2,
        node.find_or_add_child(
            entry2.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode2 == node->FindOrAddChild(&entry2, LineAndColumn{})"
    );
    check_eq!(
        child_node3,
        node.find_or_add_child(
            entry3.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode3 == node->FindOrAddChild(&entry3, LineAndColumn{})"
    );
}

pub static REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_find_or_add_child() {
    REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD.p().construct(
        Some(test_profile_node_find_or_add_child),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileNodeFindOrAddChild".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD.p());
}

pub unsafe fn test_profile_node_find_or_add_child_with_line_number() {
    CcTest::initialize_vm();
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    let root = tree.root();
    rt::scoped!(
        CodeEntry,
        a = CodeEntry::new(
            CodeTag::Function,
            c"a".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let a_node =
        root.find_or_add_child(a.p(), LineAndColumn { line: -1, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO });
    // a --(22)--> child1
    //   --(23)--> child1

    rt::scoped!(
        CodeEntry,
        child1 = CodeEntry::new(
            CodeTag::Function,
            c"child1".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child1_node =
        a_node.find_or_add_child(child1.p(), LineAndColumn { line: 22, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO });
    check_2!(child1_node, c"child1_node");
    check_eq!(
        child1_node,
        a_node.find_or_add_child(child1.p(), LineAndColumn { line: 22, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }),
        c"child1_node == a_node->FindOrAddChild(&child1, LineAndColumn{22})"
    );
    let child2_node =
        a_node.find_or_add_child(child1.p(), LineAndColumn { line: 23, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO });
    check_2!(child2_node, c"child2_node");
    check_ne!(child1_node, child2_node, c"child1_node != child2_node");
}

pub static REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_WITH_LINE_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_find_or_add_child_with_line_number() {
    REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_WITH_LINE_NUMBER.p().construct(
        Some(test_profile_node_find_or_add_child_with_line_number),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileNodeFindOrAddChildWithLineNumber".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_WITH_LINE_NUMBER.p());
}

pub unsafe fn test_profile_node_find_or_add_child_for_same_function() {
    CcTest::initialize_vm();
    let aaa = c"aaa".p();
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    let node = tree.root();
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            aaa,
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node1 = node.find_or_add_child(
        entry1.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node1, c"childNode1");
    check_eq!(
        child_node1,
        node.find_or_add_child(
            entry1.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})"
    );
    // The same function again.
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            aaa,
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    check_eq!(
        child_node1,
        node.find_or_add_child(
            entry2.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode1 == node->FindOrAddChild(&entry2, LineAndColumn{})"
    );
    // Now with a different security token.
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            aaa,
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    check_eq!(
        child_node1,
        node.find_or_add_child(
            entry3.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
        ),
        c"childNode1 == node->FindOrAddChild(&entry3, LineAndColumn{})"
    );
}

pub static REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_FOR_SAME_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_find_or_add_child_for_same_function() {
    REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_FOR_SAME_FUNCTION.p().construct(
        Some(test_profile_node_find_or_add_child_for_same_function),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileNodeFindOrAddChildForSameFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_FOR_SAME_FUNCTION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileTreeTestHelper {
    pub tree: Ptr<ProfileTree>,
}

impl ProfileTreeTestHelper {
    #[inline]
    pub unsafe fn new(tree: Ptr<ProfileTree>) -> Self { Self { tree } }

    #[inline]
    pub unsafe fn walk(
        &self,
        entry1: Ptr<CodeEntry>,
        entry2: Ptr<CodeEntry>,
        entry3: Ptr<CodeEntry>,
    ) -> Ptr<ProfileNode> {
        let mut node = self.tree.root();
        node = node.find_child(
            entry1,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        );
        if node.is_null() {
            return Ptr::null();
        }
        if !entry2.is_null() {
            node = node.find_child(
                entry2,
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
            );
            if node.is_null() {
                return Ptr::null();
            }
        }
        if !entry3.is_null() {
            node = node.find_child(
                entry3,
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
            );
        }
        node
    }
}

pub unsafe fn test_profile_tree_add_path_from_end() {
    CcTest::initialize_vm();
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            c"aaa".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            c"bbb".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            c"ccc".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    let helper = ProfileTreeTestHelper::new(tree);
    check!(helper.walk(entry1.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry1)");
    check!(helper.walk(entry2.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry2)");
    check!(helper.walk(entry3.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry3)");
    let mut path: [Ptr<CodeEntry>; 8] =
        [Ptr::null(), entry3.p(), Ptr::null(), entry2.p(), Ptr::null(), Ptr::null(), entry1.p(), Ptr::null()];
    rt::scoped!(
        vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
        path_vec = vector::with_first_first(path.p().cast(), path.p().cast::<Ptr<CodeEntry>>().add(arraysize!(path)))
    );
    tree.add_path_from_end(
        path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    check!(helper.walk(entry2.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry2)");
    check!(helper.walk(entry3.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry3)");
    let node1 = helper.walk(entry1.p(), Ptr::null(), Ptr::null());
    check_2!(node1, c"node1");
    check_eq!(0, node1.self_ticks(), c"0u == node1->self_ticks()");
    check!(helper.walk(entry1.p(), entry1.p(), Ptr::null()).is_null(), c"!helper.Walk(&entry1, &entry1)");
    check!(helper.walk(entry1.p(), entry3.p(), Ptr::null()).is_null(), c"!helper.Walk(&entry1, &entry3)");
    let node2 = helper.walk(entry1.p(), entry2.p(), Ptr::null());
    check_2!(node2, c"node2");
    check_ne!(node1, node2, c"node1 != node2");
    check_eq!(0, node2.self_ticks(), c"0u == node2->self_ticks()");
    check!(helper.walk(entry1.p(), entry2.p(), entry1.p()).is_null(), c"!helper.Walk(&entry1, &entry2, &entry1)");
    check!(helper.walk(entry1.p(), entry2.p(), entry2.p()).is_null(), c"!helper.Walk(&entry1, &entry2, &entry2)");
    let node3 = helper.walk(entry1.p(), entry2.p(), entry3.p());
    check_2!(node3, c"node3");
    check_ne!(node1, node3, c"node1 != node3");
    check_ne!(node2, node3, c"node2 != node3");
    check_eq!(1, node3.self_ticks(), c"1u == node3->self_ticks()");
    tree.add_path_from_end(
        path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    check_eq!(node1, helper.walk(entry1.p(), Ptr::null(), Ptr::null()), c"node1 == helper.Walk(&entry1)");
    check_eq!(node2, helper.walk(entry1.p(), entry2.p(), Ptr::null()), c"node2 == helper.Walk(&entry1, &entry2)");
    check_eq!(
        node3,
        helper.walk(entry1.p(), entry2.p(), entry3.p()),
        c"node3 == helper.Walk(&entry1, &entry2, &entry3)"
    );
    check_eq!(0, node1.self_ticks(), c"0u == node1->self_ticks()");
    check_eq!(0, node2.self_ticks(), c"0u == node2->self_ticks()");
    check_eq!(2, node3.self_ticks(), c"2u == node3->self_ticks()");
    let mut path2: [Ptr<CodeEntry>; 3] = [entry2.p(), entry2.p(), entry1.p()];
    rt::scoped!(
        vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
        path2_vec =
            vector::with_first_first(path2.p().cast(), path2.p().cast::<Ptr<CodeEntry>>().add(arraysize!(path2)))
    );
    tree.add_path_from_end(
        path2_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    check!(helper.walk(entry2.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry2)");
    check!(helper.walk(entry3.p(), Ptr::null(), Ptr::null()).is_null(), c"!helper.Walk(&entry3)");
    check_eq!(node1, helper.walk(entry1.p(), Ptr::null(), Ptr::null()), c"node1 == helper.Walk(&entry1)");
    check!(helper.walk(entry1.p(), entry1.p(), Ptr::null()).is_null(), c"!helper.Walk(&entry1, &entry1)");
    check!(helper.walk(entry1.p(), entry3.p(), Ptr::null()).is_null(), c"!helper.Walk(&entry1, &entry3)");
    check_eq!(node2, helper.walk(entry1.p(), entry2.p(), Ptr::null()), c"node2 == helper.Walk(&entry1, &entry2)");
    check!(helper.walk(entry1.p(), entry2.p(), entry1.p()).is_null(), c"!helper.Walk(&entry1, &entry2, &entry1)");
    check_eq!(
        node3,
        helper.walk(entry1.p(), entry2.p(), entry3.p()),
        c"node3 == helper.Walk(&entry1, &entry2, &entry3)"
    );
    check_eq!(2, node3.self_ticks(), c"2u == node3->self_ticks()");
    let node4 = helper.walk(entry1.p(), entry2.p(), entry2.p());
    check_2!(node4, c"node4");
    check_ne!(node3, node4, c"node3 != node4");
    check_eq!(1, node4.self_ticks(), c"1u == node4->self_ticks()");
}

pub static REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_tree_add_path_from_end() {
    REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END.p().construct(
        Some(test_profile_tree_add_path_from_end),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileTreeAddPathFromEnd".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END.p());
}

pub unsafe fn test_profile_tree_add_path_from_end_with_line_numbers() {
    CcTest::initialize_vm();
    rt::scoped!(
        CodeEntry,
        a = CodeEntry::new(
            CodeTag::Function,
            c"a".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        b = CodeEntry::new(
            CodeTag::Function,
            c"b".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        c = CodeEntry::new(
            CodeTag::Function,
            c"c".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    rt::scoped!(
        ProfileStackTrace,
        path = ProfileStackTrace::from_initializer_list(initializer_list::of(&[
            CodeEntryAndPosition {
                code_entry: c.p(),
                line_and_column: LineAndColumn { line: 5, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
            },
            CodeEntryAndPosition {
                code_entry: b.p(),
                line_and_column: LineAndColumn { line: 3, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
            },
            CodeEntryAndPosition {
                code_entry: a.p(),
                line_and_column: LineAndColumn { line: 1, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
            }
        ]))
    );
    tree.add_path_from_end_profile_stack_trace(
        path.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
        CpuProfilingMode::CallerLineNumbers,
    );
    let a_node = tree.root().find_child(
        a.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    tree.print();
    check_2!(a_node, c"a_node");
    let b_node = a_node.find_child(b.p(), LineAndColumn { line: 1, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO });
    check_2!(b_node, c"b_node");
    let c_node = b_node.find_child(c.p(), LineAndColumn { line: 3, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO });
    check_2!(c_node, c"c_node");
}

pub static REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END_WITH_LINE_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_tree_add_path_from_end_with_line_numbers() {
    REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END_WITH_LINE_NUMBERS.p().construct(
        Some(test_profile_tree_add_path_from_end_with_line_numbers),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileTreeAddPathFromEndWithLineNumbers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END_WITH_LINE_NUMBERS.p());
}

pub unsafe fn test_profile_tree_calculate_total_ticks() {
    CcTest::initialize_vm();
    rt::object!(empty_tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    check_eq!(0, empty_tree.root().self_ticks(), c"0u == empty_tree.root()->self_ticks()");
    empty_tree.root().increment_self_ticks();
    check_eq!(1, empty_tree.root().self_ticks(), c"1u == empty_tree.root()->self_ticks()");
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            c"aaa".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let mut e1_path: [Ptr<CodeEntry>; 1] = [entry1.p()];
    rt::scoped!(
        vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
        e1_path_vec =
            vector::with_first_first(e1_path.p().cast(), e1_path.p().cast::<Ptr<CodeEntry>>().add(arraysize!(e1_path)))
    );
    rt::object!(single_child_tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    single_child_tree.add_path_from_end(
        e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    single_child_tree.root().increment_self_ticks();
    check_eq!(1, single_child_tree.root().self_ticks(), c"1u == single_child_tree.root()->self_ticks()");
    let single_child_helper = ProfileTreeTestHelper::new(single_child_tree);
    let mut node1 = single_child_helper.walk(entry1.p(), Ptr::null(), Ptr::null());
    check_2!(node1, c"node1");
    check_eq!(1, single_child_tree.root().self_ticks(), c"1u == single_child_tree.root()->self_ticks()");
    check_eq!(1, node1.self_ticks(), c"1u == node1->self_ticks()");
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            c"bbb".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let mut e2_e1_path: [Ptr<CodeEntry>; 2] = [entry2.p(), entry1.p()];
    rt::scoped!(
        vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
        e2_e1_path_vec = vector::with_first_first(
            e2_e1_path.p().cast(),
            e2_e1_path.p().cast::<Ptr<CodeEntry>>().add(arraysize!(e2_e1_path))
        )
    );
    rt::object!(flat_tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    let flat_helper = ProfileTreeTestHelper::new(flat_tree);
    flat_tree.add_path_from_end(
        e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    flat_tree.add_path_from_end(
        e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    flat_tree.add_path_from_end(
        e2_e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    flat_tree.add_path_from_end(
        e2_e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    flat_tree.add_path_from_end(
        e2_e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    // Results in {root,0,0} -> {entry1,0,2} -> {entry2,0,3}
    check_eq!(0, flat_tree.root().self_ticks(), c"0u == flat_tree.root()->self_ticks()");
    node1 = flat_helper.walk(entry1.p(), Ptr::null(), Ptr::null());
    check_2!(node1, c"node1");
    check_eq!(2, node1.self_ticks(), c"2u == node1->self_ticks()");
    let mut node2 = flat_helper.walk(entry1.p(), entry2.p(), Ptr::null());
    check_2!(node2, c"node2");
    check_eq!(3, node2.self_ticks(), c"3u == node2->self_ticks()");
    // Must calculate {root,5,0} -> {entry1,5,2} -> {entry2,3,3}
    check_eq!(0, flat_tree.root().self_ticks(), c"0u == flat_tree.root()->self_ticks()");
    check_eq!(2, node1.self_ticks(), c"2u == node1->self_ticks()");
    let mut e2_path: [Ptr<CodeEntry>; 1] = [entry2.p()];
    rt::scoped!(
        vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
        e2_path_vec =
            vector::with_first_first(e2_path.p().cast(), e2_path.p().cast::<Ptr<CodeEntry>>().add(arraysize!(e2_path)))
    );
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            c"ccc".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    let mut e3_path: [Ptr<CodeEntry>; 1] = [entry3.p()];
    rt::scoped!(
        vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
        e3_path_vec =
            vector::with_first_first(e3_path.p().cast(), e3_path.p().cast::<Ptr<CodeEntry>>().add(arraysize!(e3_path)))
    );
    rt::object!(wide_tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    let wide_helper = ProfileTreeTestHelper::new(wide_tree);
    wide_tree.add_path_from_end(
        e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e2_e1_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e2_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e2_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e2_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e3_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e3_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e3_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    wide_tree.add_path_from_end(
        e3_path_vec.p(),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    // Results in            -> {entry1,0,2} -> {entry2,0,1}
    //            {root,0,0} -> {entry2,0,3}
    //                       -> {entry3,0,4}
    check_eq!(0, wide_tree.root().self_ticks(), c"0u == wide_tree.root()->self_ticks()");
    node1 = wide_helper.walk(entry1.p(), Ptr::null(), Ptr::null());
    check_2!(node1, c"node1");
    check_eq!(2, node1.self_ticks(), c"2u == node1->self_ticks()");
    let node1_2 = wide_helper.walk(entry1.p(), entry2.p(), Ptr::null());
    check_2!(node1_2, c"node1_2");
    check_eq!(1, node1_2.self_ticks(), c"1u == node1_2->self_ticks()");
    node2 = wide_helper.walk(entry2.p(), Ptr::null(), Ptr::null());
    check_2!(node2, c"node2");
    check_eq!(3, node2.self_ticks(), c"3u == node2->self_ticks()");
    let node3 = wide_helper.walk(entry3.p(), Ptr::null(), Ptr::null());
    check_2!(node3, c"node3");
    check_eq!(4, node3.self_ticks(), c"4u == node3->self_ticks()");
    // Calculates             -> {entry1,3,2} -> {entry2,1,1}
    //            {root,10,0} -> {entry2,3,3}
    //                        -> {entry3,4,4}
    check_eq!(0, wide_tree.root().self_ticks(), c"0u == wide_tree.root()->self_ticks()");
    check_eq!(2, node1.self_ticks(), c"2u == node1->self_ticks()");
    check_eq!(1, node1_2.self_ticks(), c"1u == node1_2->self_ticks()");
    check_eq!(3, node2.self_ticks(), c"3u == node2->self_ticks()");
    check_eq!(4, node3.self_ticks(), c"4u == node3->self_ticks()");
}

pub static REGISTER_TEST_PROFILE_TREE_CALCULATE_TOTAL_TICKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_tree_calculate_total_ticks() {
    REGISTER_TEST_PROFILE_TREE_CALCULATE_TOTAL_TICKS.p().construct(
        Some(test_profile_tree_calculate_total_ticks),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileTreeCalculateTotalTicks".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_TREE_CALCULATE_TOTAL_TICKS.p());
}

#[inline]
pub unsafe fn to_address(n: i32) -> usize { n as usize }

#[inline]
pub unsafe fn to_pointer(n: i32) -> Ptr<rt::c_void> { Ptr::new(n as usize as *mut rt::c_void) }

pub unsafe fn test_code_map_add_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"bbb\0")));
    let entry3 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"ccc\0")));
    let entry4 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"ddd\0")));
    instruction_stream_map.add_code(to_address(0x1500), entry1, 0x200);
    instruction_stream_map.add_code(to_address(0x1700), entry2, 0x100);
    instruction_stream_map.add_code(to_address(0x1900), entry3, 0x50);
    instruction_stream_map.add_code(to_address(0x1950), entry4, 0x10);
    check!(instruction_stream_map.find_entry(0, Ptr::null()).is_null(), c"!instruction_stream_map.FindEntry(0)");
    check!(
        instruction_stream_map.find_entry(to_address(0x1500 - 1), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500 - 1))"
    );
    check_eq!(
        entry1,
        instruction_stream_map.find_entry(to_address(0x1500), Ptr::null()),
        c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    check_eq!(
        entry1,
        instruction_stream_map.find_entry(to_address(0x1500 + 0x100), Ptr::null()),
        c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500 + 0x100))"
    );
    check_eq!(
        entry1,
        instruction_stream_map.find_entry(to_address(0x1500 + 0x200 - 1), Ptr::null()),
        c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500 + 0x200 - 1))"
    );
    check_eq!(
        entry2,
        instruction_stream_map.find_entry(to_address(0x1700), Ptr::null()),
        c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700))"
    );
    check_eq!(
        entry2,
        instruction_stream_map.find_entry(to_address(0x1700 + 0x50), Ptr::null()),
        c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x50))"
    );
    check_eq!(
        entry2,
        instruction_stream_map.find_entry(to_address(0x1700 + 0x100 - 1), Ptr::null()),
        c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x100 - 1))"
    );
    check!(
        instruction_stream_map.find_entry(to_address(0x1700 + 0x100), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x100))"
    );
    check!(
        instruction_stream_map.find_entry(to_address(0x1900 - 1), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1900 - 1))"
    );
    check_eq!(
        entry3,
        instruction_stream_map.find_entry(to_address(0x1900), Ptr::null()),
        c"entry3 == instruction_stream_map.FindEntry(ToAddress(0x1900))"
    );
    check_eq!(
        entry3,
        instruction_stream_map.find_entry(to_address(0x1900 + 0x28), Ptr::null()),
        c"entry3 == instruction_stream_map.FindEntry(ToAddress(0x1900 + 0x28))"
    );
    check_eq!(
        entry4,
        instruction_stream_map.find_entry(to_address(0x1950), Ptr::null()),
        c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950))"
    );
    check_eq!(
        entry4,
        instruction_stream_map.find_entry(to_address(0x1950 + 7), Ptr::null()),
        c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x7))"
    );
    check_eq!(
        entry4,
        instruction_stream_map.find_entry(to_address(0x1950 + 0x10 - 1), Ptr::null()),
        c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x10 - 1))"
    );
    check!(
        instruction_stream_map.find_entry(to_address(0x1950 + 0x10), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x10))"
    );
    check!(
        instruction_stream_map.find_entry(to_address(-1), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0xFFFFFFFF))"
    );
}

pub static REGISTER_TEST_CODE_MAP_ADD_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_add_code() {
    REGISTER_TEST_CODE_MAP_ADD_CODE.p().construct(
        Some(test_code_map_add_code),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CodeMapAddCode".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_ADD_CODE.p());
}

pub unsafe fn test_code_map_move_and_delete_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"bbb\0")));
    instruction_stream_map.add_code(to_address(0x1500), entry1, 0x200);
    instruction_stream_map.add_code(to_address(0x1700), entry2, 0x100);
    check_eq!(
        entry1,
        instruction_stream_map.find_entry(to_address(0x1500), Ptr::null()),
        c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    check_eq!(
        entry2,
        instruction_stream_map.find_entry(to_address(0x1700), Ptr::null()),
        c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700))"
    );
    instruction_stream_map.move_code(to_address(0x1500), to_address(0x1700)); // Deprecate bbb.
    check!(
        instruction_stream_map.find_entry(to_address(0x1500), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    check_eq!(
        entry1,
        instruction_stream_map.find_entry(to_address(0x1700), Ptr::null()),
        c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1700))"
    );
}

pub static REGISTER_TEST_CODE_MAP_MOVE_AND_DELETE_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_move_and_delete_code() {
    REGISTER_TEST_CODE_MAP_MOVE_AND_DELETE_CODE.p().construct(
        Some(test_code_map_move_and_delete_code),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CodeMapMoveAndDeleteCode".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_MOVE_AND_DELETE_CODE.p());
}

pub unsafe fn test_code_map_clear() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"bbb\0")));
    instruction_stream_map.add_code(to_address(0x1500), entry1, 0x200);
    instruction_stream_map.add_code(to_address(0x1700), entry2, 0x100);
    instruction_stream_map.clear();
    check!(
        instruction_stream_map.find_entry(to_address(0x1500), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    check!(
        instruction_stream_map.find_entry(to_address(0x1700), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1700))"
    );
    // Check that Clear() doesn't cause issues if called twice.
    instruction_stream_map.clear();
}

pub static REGISTER_TEST_CODE_MAP_CLEAR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_clear() {
    REGISTER_TEST_CODE_MAP_CLEAR.p().construct(
        Some(test_code_map_clear),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CodeMapClear".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_CLEAR.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSetup {
    pub old_flag_prof_browser_mode: bool,
}

impl TestSetup {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { old_flag_prof_browser_mode: V8_FLAGS.prof_browser_mode.to_value() };
        V8_FLAGS.prof_browser_mode.set(false);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { V8_FLAGS.prof_browser_mode.set(self.old_flag_prof_browser_mode); }
}

impl rt::Destroy for TestSetup {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSetup) { TestSetup::destroy(&*this) }
}

pub unsafe fn test_symbolize_tick_sample() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"bbb\0")));
    let entry3 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"ccc\0")));
    symbolizer.instruction_stream_map().add_code(to_address(0x1500), entry1, 0x200);
    symbolizer.instruction_stream_map().add_code(to_address(0x1700), entry2, 0x100);
    symbolizer.instruction_stream_map().add_code(to_address(0x1900), entry3, 0x50);
    // We are building the following calls tree:
    //      -> aaa         - sample1
    //  aaa -> bbb -> ccc  - sample2
    //      -> ccc -> aaa  - sample3
    rt::local!(sample1 = TickSample::construct());
    sample1.m().pc = to_pointer(0x1600);
    sample1.m().tos = to_pointer(0x1500);
    sample1.m().stack[0] = to_pointer(0x1510);
    sample1.m().frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = symbolizer.symbolize_tick_sample(sample1));
    let stack_trace = symbolized.stack_trace.p();
    check_eq_2!(2, stack_trace.size(), c"2 == stack_trace.size()");
    check_eq!(entry1, stack_trace.index_mut(0).code_entry, c"entry1 == stack_trace[0].code_entry");
    check_eq!(entry1, stack_trace.index_mut(1).code_entry, c"entry1 == stack_trace[1].code_entry");
    rt::local!(sample2 = TickSample::construct());
    sample2.m().pc = to_pointer(0x1925);
    sample2.m().tos = to_pointer(0x1900);
    sample2.m().stack[0] = to_pointer(0x1780);
    sample2.m().stack[1] = to_pointer(0x10000); // non-existent.
    sample2.m().stack[2] = to_pointer(0x1620);
    sample2.m().frames_count = 3;
    {
        rt::object!(SymbolizedSample, t = symbolizer.symbolize_tick_sample(sample2));
        symbolized.assign_move(t);
    }
    stack_trace.assign_value(symbolized.stack_trace.p());
    check_eq_2!(4, stack_trace.size(), c"4 == stack_trace.size()");
    check_eq!(entry3, stack_trace.index_mut(0).code_entry, c"entry3 == stack_trace[0].code_entry");
    check_eq!(entry2, stack_trace.index_mut(1).code_entry, c"entry2 == stack_trace[1].code_entry");
    let _cmp = cmp_eq_impl_ptrrtcvoid(Ptr::null(), stack_trace.index_mut(2).code_entry);
    rt::check!(_cmp, v8_fatal, c"nullptr == stack_trace[2].code_entry");
    check_eq!(entry1, stack_trace.index_mut(3).code_entry, c"entry1 == stack_trace[3].code_entry");
    rt::local!(sample3 = TickSample::construct());
    sample3.m().pc = to_pointer(0x1510);
    sample3.m().tos = to_pointer(0x1500);
    sample3.m().stack[0] = to_pointer(0x1910);
    sample3.m().stack[1] = to_pointer(0x1610);
    sample3.m().frames_count = 2;
    {
        rt::object!(SymbolizedSample, t = symbolizer.symbolize_tick_sample(sample3));
        symbolized.assign_move(t);
    }
    stack_trace.assign_value(symbolized.stack_trace.p());
    check_eq_2!(3, stack_trace.size(), c"3 == stack_trace.size()");
    check_eq!(entry1, stack_trace.index_mut(0).code_entry, c"entry1 == stack_trace[0].code_entry");
    check_eq!(entry3, stack_trace.index_mut(1).code_entry, c"entry3 == stack_trace[1].code_entry");
    check_eq!(entry1, stack_trace.index_mut(2).code_entry, c"entry1 == stack_trace[2].code_entry");
}

pub static REGISTER_TEST_SYMBOLIZE_TICK_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_symbolize_tick_sample() {
    REGISTER_TEST_SYMBOLIZE_TICK_SAMPLE.p().construct(
        Some(test_symbolize_tick_sample),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"SymbolizeTickSample".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SYMBOLIZE_TICK_SAMPLE.p());
}

pub unsafe fn check_node_ids(node: Ptr<ProfileNode>, expected_id: Ptr<u32>) {
    let v = *expected_id;
    *expected_id.m() = v.wrapping_add(1);
    let _cmp = v == node.id();
    rt::check!(_cmp, v8_fatal, c"(*expectedId)++ == node->id()");
    let range = node.children();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let child = *begin.deref();
        check_node_ids(child, expected_id);
        begin.inc();
    }
}

pub unsafe fn test_sample_ids() {
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    profiles.set_cpu_profiler(profiler);
    let id: u32 = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"bbb\0")));
    let entry3 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"ccc\0")));
    symbolizer.instruction_stream_map().add_code(to_address(0x1500), entry1, 0x200);
    symbolizer.instruction_stream_map().add_code(to_address(0x1700), entry2, 0x100);
    symbolizer.instruction_stream_map().add_code(to_address(0x1900), entry3, 0x50);
    // We are building the following calls tree:
    //                    -> aaa #3           - sample1
    // (root)#1 -> aaa #2 -> bbb #4 -> ccc #5 - sample2
    //                    -> ccc #6 -> aaa #7 - sample3
    rt::local!(sample1 = TickSample::construct());
    sample1.m().timestamp = TimeTicks::now();
    sample1.m().pc = to_pointer(0x1600);
    sample1.m().stack[0] = to_pointer(0x1510);
    sample1.m().frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = symbolizer.symbolize_tick_sample(sample1));
    profiles.add_path_to_current_profiles(
        sample1.timestamp,
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::<usize>::from_value_i32(1),
        Ptr::null(),
    );
    rt::local!(sample2 = TickSample::construct());
    sample2.m().timestamp = TimeTicks::now();
    sample2.m().pc = to_pointer(0x1925);
    sample2.m().stack[0] = to_pointer(0x1780);
    sample2.m().stack[1] = to_pointer(0x10000); // non-existent.
    sample2.m().stack[2] = to_pointer(0x1620);
    sample2.m().frames_count = 3;
    {
        rt::object!(SymbolizedSample, t = symbolizer.symbolize_tick_sample(sample2));
        symbolized.assign_move(t);
    }
    profiles.add_path_to_current_profiles(
        sample2.timestamp,
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::<usize>::from_value_i32(2),
        Ptr::null(),
    );
    rt::local!(sample3 = TickSample::construct());
    sample3.m().timestamp = TimeTicks::now();
    sample3.m().pc = to_pointer(0x1510);
    sample3.m().stack[0] = to_pointer(0x1910);
    sample3.m().stack[1] = to_pointer(0x1610);
    sample3.m().frames_count = 2;
    {
        rt::object!(SymbolizedSample, t = symbolizer.symbolize_tick_sample(sample3));
        symbolized.assign_move(t);
    }
    profiles.add_path_to_current_profiles(
        sample3.timestamp,
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::<usize>::from_value_i32(3),
        Ptr::null(),
    );
    let profile = profiles.stop_profiling(id);
    let mut node_id: u32 = 1;
    check_node_ids(profile.top_down().root(), node_id.p());
    check_eq!(7, node_id.wrapping_sub(1), c"7u == nodeId - 1");
    check_eq!(3, profile.samples_count(), c"3 == profile->samples_count()");
    let mut expected_id: [u32; 3] = [3, 5, 7];
    for i in 0..3i32 {
        check_eq!(
            *expected_id.p().cast::<u32>().offset(i as isize),
            profile.sample(i).node.id(),
            c"expected_id[i] == profile->sample(i).node->id()"
        );
        let _cmp = cmp_eq_impl_usize(
            *EXPECTED_TRACE_ID.p().cast::<usize>().offset(i as isize),
            profile.sample(i).trace_id.p(),
        );
        rt::check!(_cmp, v8_fatal, c"expected_trace_id[i] == profile->sample(i).trace_id");
    }
}

pub static REGISTER_TEST_SAMPLE_IDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_ids() {
    REGISTER_TEST_SAMPLE_IDS.p().construct(
        Some(test_sample_ids),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"SampleIds".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_IDS.p());
}

pub static EXPECTED_TRACE_ID: rt::Const<[usize; 3]> = rt::Const::new([1, 2, 3]);

pub unsafe fn test_sample_ids_stop_profiling_by_profiler_id() {
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    profiles.set_cpu_profiler(profiler);
    let result: CpuProfilingResult = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    };
    let _cmp = matches!(result.status, CpuProfilingStatus::Started);
    rt::check!(_cmp, v8_fatal, c"result.status == CpuProfilingStatus::kStarted");
    let profile = profiles.stop_profiling(result.id);
    let _cmp = !profile.is_null();
    rt::check!(_cmp, v8_fatal, c"profile != nullptr");
}

pub static REGISTER_TEST_SAMPLE_IDS_STOP_PROFILING_BY_PROFILER_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_ids_stop_profiling_by_profiler_id() {
    REGISTER_TEST_SAMPLE_IDS_STOP_PROFILING_BY_PROFILER_ID.p().construct(
        Some(test_sample_ids_stop_profiling_by_profiler_id),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"SampleIds_StopProfilingByProfilerId".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_IDS_STOP_PROFILING_BY_PROFILER_ID.p());
}

pub unsafe fn test_cpu_profiles_collection_duplicate_id() {
    rt::object!(collection = CpuProfilesCollection::construct(CcTest::i_isolate()));
    rt::object!(
        profiler = CpuProfiler::construct(
            CcTest::i_isolate(),
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    collection.set_cpu_profiler(profiler);
    let profile_result: CpuProfilingResult = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        collection.start_profiling(Ptr::null(), t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    };
    let _cmp = matches!(profile_result.status, CpuProfilingStatus::Started);
    rt::check!(_cmp, v8_fatal, c"CpuProfilingStatus::kStarted == profile_result.status");
    let _cmp =
        matches!(collection.start_profiling_for_testing(profile_result.id).status, CpuProfilingStatus::AlreadyStarted);
    rt::check!(
        _cmp,
        v8_fatal,
        c"CpuProfilingStatus::kAlreadyStarted == collection.StartProfilingForTesting(profile_result.id).status"
    );
    collection.stop_profiling(profile_result.id);
}

pub static REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profiles_collection_duplicate_id() {
    REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_ID.p().construct(
        Some(test_cpu_profiles_collection_duplicate_id),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CpuProfilesCollectionDuplicateId".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_ID.p());
}

pub unsafe fn test_cpu_profiles_collection_duplicate_title() {
    rt::object!(collection = CpuProfilesCollection::construct(CcTest::i_isolate()));
    rt::object!(
        profiler = CpuProfiler::construct(
            CcTest::i_isolate(),
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    collection.set_cpu_profiler(profiler);
    let profile_result: CpuProfilingResult = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        collection.start_profiling(c"duplicate".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    };
    let _cmp = matches!(profile_result.status, CpuProfilingStatus::Started);
    rt::check!(_cmp, v8_fatal, c"CpuProfilingStatus::kStarted == profile_result.status");
    let _cmp: bool = {
        rt::temp!(t, CpuProfilingOptions);
        t.p().construct(
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::new(),
            CpuProfileSource::Unspecified,
        );
        matches!(
            collection.start_profiling(c"duplicate".p(), t.live(), unique_ptr::from_ptrrtcvoid(Ptr::null())).status,
            CpuProfilingStatus::AlreadyStarted
        )
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"CpuProfilingStatus::kAlreadyStarted == collection.StartProfiling(\"duplicate\").status"
    );
    collection.stop_profiling(profile_result.id);
}

pub static REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_TITLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profiles_collection_duplicate_title() {
    REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_TITLE.p().construct(
        Some(test_cpu_profiles_collection_duplicate_title),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CpuProfilesCollectionDuplicateTitle".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_TITLE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateImpl {
    pub base: DiscardedSamplesDelegate,
}

rt::derives!(DiscardedSamplesDelegateImpl, base: DiscardedSamplesDelegate);

impl DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: DiscardedSamplesDelegate::new_copy(other.base.p()) };
        this.vptr = Ptr::new(rt::table!(DISCARDED_SAMPLES_DELEGATE_IMPL_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DiscardedSamplesDelegateImplVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiscardedSamplesDelegate::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DiscardedSamplesDelegate::new() };
        this.vptr = Ptr::new(rt::table!(DISCARDED_SAMPLES_DELEGATE_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn notify(&self) {
        check_gt_2!(self.get_id(), 0, c"GetId() > 0");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateImplVtable {
    pub destroy: unsafe fn(*mut DiscardedSamplesDelegateImpl),
    pub delete: unsafe fn(*mut DiscardedSamplesDelegateImpl),
    pub notify: unsafe fn(*mut DiscardedSamplesDelegateImpl),
}

impl rt::Destroy for DiscardedSamplesDelegateImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiscardedSamplesDelegateImpl) { DiscardedSamplesDelegateImpl::destroy(&*this) }
}

pub static DISCARDED_SAMPLES_DELEGATE_IMPL_VTABLE: rt::Const<(rt::VTable<DiscardedSamplesDelegateImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiscardedSamplesDelegateImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            notify: |p0| unsafe { (*p0).notify() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: TestPlatform,
    pub mock_task_runner: shared_ptr<MockPlatformMockTaskRunner>,
}

rt::derives!(MockPlatform, base: TestPlatform);

impl MockPlatform {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockPlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.mock_task_runner.destroy();
        TestPlatform::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunner {
    pub base: TaskRunner,
    pub posted_count: i32,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
    pub tasks: VectorTask,
}

rt::derives!(MockPlatformMockTaskRunner, base: TaskRunner);

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(&self, mut task: unique_ptr<Task, default_delete<Task>>, p2: Ptr<SourceLocation>) {
        let _task = rt::guard(task.p());
        self.tasks.push_back(task.p());
        self.m().posted_count = self.posted_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        p3: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task.assign_move::<(), (), ()>(task.p());
        self.m().delay = delay_in_seconds;
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        p2: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { false }

    /// The runner supports non-nestable tasks (as that's required by cctests)
    /// but they are never executed.
    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn posted_count(&self) -> i32 { self.posted_count }

    #[inline]
    pub unsafe fn clear_tasks(&self) {
        self.tasks.clear_2();
        self.task.reset::<(), (), (), ()>(Ptr::null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatformMockTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const MockPlatformMockTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const MockPlatformMockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockPlatformMockTaskRunner),
    pub delete: unsafe fn(*mut MockPlatformMockTaskRunner),
    pub post_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe fn(*mut MockPlatformMockTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut MockPlatformMockTaskRunner, usize, *const SourceLocation),
}

impl MockPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestPlatform::new(),
            mock_task_runner: shared_ptr::with_ptr::<
                shared_ptr_shared_ptr_default_delete<MockPlatformMockTaskRunner, MockPlatformMockTaskRunner>,
            >(rt::new_at(
                rt::operator_new(size_of::<MockPlatformMockTaskRunner>()).cast::<MockPlatformMockTaskRunner>(),
                MockPlatformMockTaskRunner::new(),
            )),
        };
        this.vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        &self,
        p1: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        shared_ptr::from_shared_ptr_copy(self.mock_task_runner)
    }

    #[inline]
    pub unsafe fn posted_count(&self) -> i32 { self.mock_task_runner.posted_count() }

    #[inline]
    pub unsafe fn clear_tasks(&self) { self.mock_task_runner.clear_tasks(); }
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TaskRunner::new(),
            posted_count: 0,
            delay: -1.0,
            task: unique_ptr::new(),
            tasks: VectorTask::new(),
        };
        this.vptr = Ptr::new(rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockPlatformMockTaskRunnerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE));
        self.tasks.destroy_2();
        self.task.destroy::<(), (), (), ()>();
        TaskRunner::destroy(self);
    }
}

pub static MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockPlatformMockTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockPlatformMockTaskRunnerVtable {
            idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
            non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
            non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut TaskRunner).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut TaskRunner).post_non_nestable_delayed_task_impl(
                    rt::same_bytes(p1),
                    p2,
                    Ptr::new(p3),
                )
            },
            post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformVtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub get_page_allocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MockPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MockPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MockPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut MockPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut MockPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut MockPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MockPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, f64, *const SourceLocation),
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut TestPlatform).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut TestPlatform).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { Ptr::new(p0 as *mut TestPlatform).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe {
            Ptr::new(p0 as *mut TestPlatform).monotonically_increasing_time()
        },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut TestPlatform).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut TestPlatform).create_job_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut TestPlatform).post_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut TestPlatform).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockPlatform, default_delete<MockPlatform>>>(
                MockPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_max_samples_callback(platform: Ptr<MockPlatform>) {
    let isolate = CcTest::i_isolate();
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    profiles.set_cpu_profiler(profiler);
    rt::scoped!(unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>, impl_ = make_unique::<_, unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>>(DiscardedSamplesDelegateImpl::new_move(Ptr::to(&mut rt::scoped(DiscardedSamplesDelegateImpl::new()).0))));
    let id: u32 = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                1,
                1,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles
            .start_profiling(
                a,
                t,
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_unique_ptr(
                    impl_.p(),
                ),
            )
            .id
    };
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    rt::local!(sample1 = TickSample::construct());
    sample1.m().timestamp = TimeTicks::now();
    sample1.m().pc = to_pointer(0x1600);
    sample1.m().stack[0] = to_pointer(0x1510);
    sample1.m().frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = symbolizer.symbolize_tick_sample(sample1));
    profiles.add_path_to_current_profiles(
        sample1.timestamp,
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::from_nullopt_t(NULLOPT),
        Ptr::null(),
    );
    check_eq!(0, platform.posted_count(), c"0 == platform.posted_count()");
    rt::local!(sample2 = TickSample::construct());
    sample2.m().timestamp = TimeTicks::now();
    sample2.m().pc = to_pointer(0x1925);
    sample2.m().stack[0] = to_pointer(0x1780);
    sample2.m().stack[1] = to_pointer(0x1760);
    sample2.m().frames_count = 2;
    {
        rt::object!(SymbolizedSample, t = symbolizer.symbolize_tick_sample(sample2));
        symbolized.assign_move(t);
    }
    profiles.add_path_to_current_profiles(
        sample2.timestamp,
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::from_nullopt_t(NULLOPT),
        Ptr::null(),
    );
    check_eq!(1, platform.posted_count(), c"1 == platform.posted_count()");
    rt::local!(sample3 = TickSample::construct());
    sample3.m().timestamp = TimeTicks::now();
    sample3.m().pc = to_pointer(0x1510);
    sample3.m().stack[0] = to_pointer(0x1780);
    sample3.m().stack[1] = to_pointer(0x1760);
    sample3.m().stack[2] = to_pointer(0x1740);
    sample3.m().frames_count = 3;
    {
        rt::object!(SymbolizedSample, t = symbolizer.symbolize_tick_sample(sample3));
        symbolized.assign_move(t);
    }
    profiles.add_path_to_current_profiles(
        sample3.timestamp,
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::from_nullopt_t(NULLOPT),
        Ptr::null(),
    );
    check_eq!(1, platform.posted_count(), c"1 == platform.posted_count()");
    // Teardown
    profiles.stop_profiling(id);
    platform.clear_tasks();
}

pub unsafe fn test_without_platform_max_samples_callback() {
    test_max_samples_callback(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_MAX_SAMPLES_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_max_samples_callback() {
    REGISTER_TEST_MAX_SAMPLES_CALLBACK.p().construct(
        Some(test_without_platform_max_samples_callback),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"MaxSamplesCallback".p(),
        true,
        true,
        Ptr::null(),
        Closure { _empty: 0 }.to_fn(),
    );
    rt::at_exit!(REGISTER_TEST_MAX_SAMPLES_CALLBACK.p());
}

pub unsafe fn test_no_samples() {
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    profiles.set_cpu_profiler(profiler);
    let id: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(Ptr::null(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    symbolizer.instruction_stream_map().add_code(to_address(0x1500), entry1, 0x200);
    // We are building the following calls tree:
    // (root)#1 -> aaa #2 -> aaa #3 - sample1
    rt::local!(sample1 = TickSample::construct());
    sample1.m().pc = to_pointer(0x1600);
    sample1.m().stack[0] = to_pointer(0x1510);
    sample1.m().frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = symbolizer.symbolize_tick_sample(sample1));
    profiles.add_path_to_current_profiles(
        TimeTicks::now(),
        symbolized.stack_trace.p(),
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        embedder_state_tag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional_2::from_nullopt_t(NULLOPT),
        Ptr::null(),
    );
    let profile = profiles.stop_profiling(id);
    let mut node_id: u32 = 1;
    check_node_ids(profile.top_down().root(), node_id.p());
    check_eq!(3, node_id.wrapping_sub(1), c"3u == nodeId - 1");
    check_eq!(1, profile.samples_count(), c"1 == profile->samples_count()");
}

pub static REGISTER_TEST_NO_SAMPLES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_samples() {
    REGISTER_TEST_NO_SAMPLES.p().construct(
        Some(test_no_samples),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"NoSamples".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_SAMPLES.p());
}

pub unsafe fn pick_child(parent: Ptr<ProfileNode>, name: Ptr<i8>) -> Ptr<ProfileNode> {
    let range = parent.children();
    let begin = range.begin();
    let end = range.end();
    while !eq_wrap_iter(begin, end) {
        let child = *begin.deref();
        if strcmp(child.entry().name().raw(), name.raw()) == 0 {
            return child;
        }
        begin.inc();
    }
    Ptr::null()
}

pub unsafe fn test_record_stack_trace_at_start_profiling() {
    // This test does not pass with inlining enabled since inlined functions
    // don't appear in the stack trace.
    V8_FLAGS.turbo_inlining.set(false);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let p = rt::operator_new(size_of::<CpuProfiler>()).cast::<CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<CpuProfiler, default_delete<CpuProfiler>>, iprofiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::with_ptr(p));
    ProfilerExtension::set_profiler_2(iprofiler.get());
    compile_run_str(
        c"function c() { startProfiling(); }\nfunction b() { c(); }\nfunction a() { b(); }\na();\nstopProfiling();".p(),
    );
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    let profile = iprofiler.get_profile(0);
    let top_down = profile.top_down();
    let mut current = top_down.root();
    current.print(0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     a
    //       b
    //         c
    // There can also be:
    //           startProfiling
    // if the sampler managed to get a tick.
    current = pick_child(current, Ptr::new(rt::EMPTY.as_ptr()));
    check_2!(current, c"const_cast<ProfileNode*>(current)");
    current = pick_child(current, c"a".p());
    check_2!(current, c"const_cast<ProfileNode*>(current)");
    current = pick_child(current, c"b".p());
    check_2!(current, c"const_cast<ProfileNode*>(current)");
    current = pick_child(current, c"c".p());
    check_2!(current, c"const_cast<ProfileNode*>(current)");
    check!(
        current.children().empty() || current.children().size() == 1,
        c"current->children()->empty() || current->children()->size() == 1"
    );
    if current.children().size() == 1 {
        current = pick_child(current, c"startProfiling".p());
        check!(current.children().empty(), c"current->children()->empty()");
    }
}

pub static REGISTER_TEST_RECORD_STACK_TRACE_AT_START_PROFILING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_record_stack_trace_at_start_profiling() {
    REGISTER_TEST_RECORD_STACK_TRACE_AT_START_PROFILING.p().construct(
        Some(test_record_stack_trace_at_start_profiling),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"RecordStackTraceAtStartProfiling".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_RECORD_STACK_TRACE_AT_START_PROFILING.p());
}

pub unsafe fn test_issue51919() {
    rt::object!(collection = CpuProfilesCollection::construct(CcTest::i_isolate()));
    rt::object!(
        profiler = CpuProfiler::construct(
            CcTest::i_isolate(),
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    collection.set_cpu_profiler(profiler);
    rt::local!(titles, array<array<i8, 16>, 100>);
    for i in 0..CpuProfilesCollection::MAX_SIMULTANEOUS_PROFILES {
        snprintf(span::from_array_mut(titles.index_mut(i as usize)), c"%d".p(), rt::va!(i));
        let _cmp: bool = {
            let a = titles.index_mut(i as usize).data_mut();
            rt::temp!(t, CpuProfilingOptions);
            t.p().construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified,
            );
            matches!(
                collection.start_profiling(a, t.live(), unique_ptr::from_ptrrtcvoid(Ptr::null())).status,
                CpuProfilingStatus::Started
            )
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"CpuProfilingStatus::kStarted == collection.StartProfiling(titles[i].data()).status"
        );
    }
    let _cmp: bool = {
        rt::temp!(t, CpuProfilingOptions);
        t.p().construct(
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::new(),
            CpuProfileSource::Unspecified,
        );
        matches!(
            collection.start_profiling(c"maximum".p(), t.live(), unique_ptr::from_ptrrtcvoid(Ptr::null())).status,
            CpuProfilingStatus::ErrorTooManyProfilers
        )
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"CpuProfilingStatus::kErrorTooManyProfilers == collection.StartProfiling(\"maximum\").status"
    );
}

pub static REGISTER_TEST_ISSUE51919: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_issue51919() {
    REGISTER_TEST_ISSUE51919.p().construct(
        Some(test_issue51919),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"Issue51919".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISSUE51919.p());
}

pub unsafe fn pick_child_cpu_profile_node(parent: Ptr<CpuProfileNode>, name: Ptr<i8>) -> Ptr<CpuProfileNode> {
    let mut i: i32 = 0;
    while i < parent.get_children_count() {
        {
            let child = parent.get_child(i);
            rt::object!(
                function_name = Utf8Value::construct(CcTest::isolate(), Local::from_local(child.get_function_name()))
            );
            if strcmp((*function_name).deref_mut().raw(), name.raw()) == 0 {
                return child;
            }
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn test_profile_node_script_id() {
    // This test does not pass with inlining enabled since inlined functions
    // don't appear in the stack trace.
    V8_FLAGS.turbo_inlining.set(false);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let p = rt::operator_new(size_of::<CpuProfiler>()).cast::<CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<CpuProfiler, default_delete<CpuProfiler>>, iprofiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::with_ptr(p));
    ProfilerExtension::set_profiler_2(iprofiler.get());
    let script_a = v8_compile(v8_str(c"function a() { startProfiling(); }\n".p()));
    Ptr::to(&mut script_a.run(env)).to_local_checked();
    let script_b = v8_compile(v8_str(c"function b() { a(); }\nb();\nstopProfiling();\n".p()));
    Ptr::to(&mut script_b.run(env)).to_local_checked();
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    let profile = *LAST_PROFILE.p();
    let mut current = profile.get_top_down_root();
    current.cast::<ProfileNode>().print(0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     b
    //       a
    // There can also be:
    //         startProfiling
    // if the sampler managed to get a tick.
    current = pick_child_cpu_profile_node(current, Ptr::new(rt::EMPTY.as_ptr()));
    check_2!(current, c"const_cast<v8::CpuProfileNode*>(current)");
    current = pick_child_cpu_profile_node(current, c"b".p());
    check_2!(current, c"const_cast<v8::CpuProfileNode*>(current)");
    check_eq!(script_b.script_id(), current.get_script_id(), c"script_b->ScriptId() == current->GetScriptId()");
    current = pick_child_cpu_profile_node(current, c"a".p());
    check_2!(current, c"const_cast<v8::CpuProfileNode*>(current)");
    check_eq!(script_a.script_id(), current.get_script_id(), c"script_a->ScriptId() == current->GetScriptId()");
}

pub static REGISTER_TEST_PROFILE_NODE_SCRIPT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_script_id() {
    REGISTER_TEST_PROFILE_NODE_SCRIPT_ID.p().construct(
        Some(test_profile_node_script_id),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"ProfileNodeScriptId".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_SCRIPT_ID.p());
}

pub static LINE_NUMBER_TEST_SOURCE_EXISTING_FUNCTIONS: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function foo_at_the_first_line() {\n}\nfoo_at_the_first_line();\nfunction lazy_func_at_forth_line() {}\n"
        .as_ptr(),
));

pub static LINE_NUMBER_TEST_SOURCE_PROFILE_TIME_FUNCTIONS: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"// Empty first line\nfunction bar_at_the_second_line() {\n  foo_at_the_first_line();\n}\nbar_at_the_second_line();\nfunction lazy_func_at_6th_line() {}".as_ptr()));

pub unsafe fn get_function_line_number(
    profiler: Ptr<CpuProfiler>,
    env: Ptr<LocalContext>,
    isolate: Ptr<isolate::Isolate>,
    name: Ptr<i8>,
) -> i32 {
    let instruction_stream_map = profiler.symbolizer().instruction_stream_map();
    let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        Local::<Function>::cast(
            Ptr::to(&mut env.arrow().global().get(env.local(), Local::from_local(v8_str(name)))).to_local_checked(),
        )
        .deref(),
    ));
    let func_entry = instruction_stream_map.find_entry(func.abstract_code(isolate).instruction_start(), Ptr::null());
    if func_entry.is_null() {
        fatal!(c"%s".p(), name);
    }
    func_entry.line_and_column().line
}

pub unsafe fn test_line_number() {
    CcTest::initialize_vm();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = CcTest::i_isolate();
    let _test_setup = rt::scoped(TestSetup::new());
    let _scope = rt::scoped(handles::HandleScope::new(isolate));
    compile_run_str(*LINE_NUMBER_TEST_SOURCE_EXISTING_FUNCTIONS.p());
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_str(c"LineNumber".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    compile_run_str(*LINE_NUMBER_TEST_SOURCE_PROFILE_TIME_FUNCTIONS.p());
    profiler.processor().stop_synchronously();
    let is_lazy = V8_FLAGS.lazy.to_value();
    check_eq!(
        1,
        get_function_line_number(profiler, env, isolate, c"foo_at_the_first_line".p()),
        c"1 == GetFunctionLineNumber(&profiler, &env, isolate, \"foo_at_the_first_line\")"
    );
    check_eq!(
        (if is_lazy { 0 } else { 4 }),
        get_function_line_number(profiler, env, isolate, c"lazy_func_at_forth_line".p()),
        c"is_lazy ? 0 : 4 == GetFunctionLineNumber(&profiler, &env, isolate, \"lazy_func_at_forth_line\")"
    );
    check_eq!(
        2,
        get_function_line_number(profiler, env, isolate, c"bar_at_the_second_line".p()),
        c"2 == GetFunctionLineNumber(&profiler, &env, isolate, \"bar_at_the_second_line\")"
    );
    check_eq!(
        (if is_lazy { 0 } else { 6 }),
        get_function_line_number(profiler, env, isolate, c"lazy_func_at_6th_line".p()),
        c"is_lazy ? 0 : 6 == GetFunctionLineNumber(&profiler, &env, isolate, \"lazy_func_at_6th_line\")"
    );
    profiler.stop_profiling(c"LineNumber".p());
}

pub static REGISTER_TEST_LINE_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_line_number() {
    REGISTER_TEST_LINE_NUMBER.p().construct(
        Some(test_line_number),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"LineNumber".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LINE_NUMBER.p());
}

pub unsafe fn test_bailout_reason() {
    V8_FLAGS.allow_natives_syntax.set(true);
    V8_FLAGS.turbofan.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let p = rt::operator_new(size_of::<CpuProfiler>()).cast::<CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<CpuProfiler, default_delete<CpuProfiler>>, iprofiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::with_ptr(p));
    ProfilerExtension::set_profiler_2(iprofiler.get());
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    compile_run_str(c"function Debugger() {\n  startProfiling();\n}Debugger".p()).as_function();
    compile_run_str(c"%PrepareFunctionForOptimization(Debugger);%OptimizeFunctionOnNextCall(Debugger);%NeverOptimizeFunction(Debugger);Debugger();stopProfiling()".p());
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    let profile = *LAST_PROFILE.p();
    check_2!(profile, c"profile");
    let mut current = profile.get_top_down_root();
    current.cast::<ProfileNode>().print(0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     kOptimizationDisabledForTest
    current = pick_child_cpu_profile_node(current, Ptr::new(rt::EMPTY.as_ptr()));
    check_2!(current, c"const_cast<v8::CpuProfileNode*>(current)");
    current = pick_child_cpu_profile_node(current, c"Debugger".p());
    check_2!(current, c"const_cast<v8::CpuProfileNode*>(current)");
    check!(
        strcmp(c"Optimization is always disabled".as_ptr(), current.get_bailout_reason().raw()) == 0,
        c"!strcmp(\"Optimization is always disabled\", current->GetBailoutReason())"
    );
}

pub static REGISTER_TEST_BAILOUT_REASON: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bailout_reason() {
    REGISTER_TEST_BAILOUT_REASON.p().construct(
        Some(test_bailout_reason),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"BailoutReason".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BAILOUT_REASON.p());
}

pub unsafe fn test_node_source_types() {
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), Ptr::null()));
    rt::scoped!(
        CodeEntry,
        function_entry = CodeEntry::new(
            CodeTag::Function,
            c"function".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[function_entry.p()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        builtin_entry = CodeEntry::new(
            CodeTag::Builtin,
            c"builtin".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[builtin_entry.p()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        callback_entry = CodeEntry::new(
            CodeTag::Callback,
            c"callback".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[callback_entry.p()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        regex_entry = CodeEntry::new(
            CodeTag::RegExp,
            c"regex".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[regex_entry.p()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        stub_entry = CodeEntry::new(
            CodeTag::Stub,
            c"stub".p(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            false,
            CodeEntryCodeType::JS
        )
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[stub_entry.p()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CodeEntry::gc_entry()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CodeEntry::idle_entry()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    tree.add_path_from_end(
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CodeEntry::program_entry()]))).0),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    tree.add_path_from_end(
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CodeEntry::unresolved_entry()]))).0,
        ),
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    let root = tree.root();
    check_2!(root, c"root");
    let _cmp = matches!(root.source_type(), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"root->source_type() == v8::CpuProfileNode::kInternal");
    let function_node = pick_child(root, c"function".p());
    check_2!(function_node, c"function_node");
    let _cmp = matches!(function_node.source_type(), CpuProfileNodeSourceType::Script);
    rt::check!(_cmp, v8_fatal, c"function_node->source_type() == v8::CpuProfileNode::kScript");
    let builtin_node = pick_child(root, c"builtin".p());
    check_2!(builtin_node, c"builtin_node");
    let _cmp = matches!(builtin_node.source_type(), CpuProfileNodeSourceType::Builtin);
    rt::check!(_cmp, v8_fatal, c"builtin_node->source_type() == v8::CpuProfileNode::kBuiltin");
    let callback_node = pick_child(root, c"callback".p());
    check_2!(callback_node, c"callback_node");
    let _cmp = matches!(callback_node.source_type(), CpuProfileNodeSourceType::Callback);
    rt::check!(_cmp, v8_fatal, c"callback_node->source_type() == v8::CpuProfileNode::kCallback");
    let regex_node = pick_child(root, c"regex".p());
    check_2!(regex_node, c"regex_node");
    let _cmp = matches!(regex_node.source_type(), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"regex_node->source_type() == v8::CpuProfileNode::kInternal");
    let stub_node = pick_child(root, c"stub".p());
    check_2!(stub_node, c"stub_node");
    let _cmp = matches!(stub_node.source_type(), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"stub_node->source_type() == v8::CpuProfileNode::kInternal");
    let gc_node = pick_child(root, c"(garbage collector)".p());
    check_2!(gc_node, c"gc_node");
    let _cmp = matches!(gc_node.source_type(), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"gc_node->source_type() == v8::CpuProfileNode::kInternal");
    let idle_node = pick_child(root, c"(idle)".p());
    check_2!(idle_node, c"idle_node");
    let _cmp = matches!(idle_node.source_type(), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"idle_node->source_type() == v8::CpuProfileNode::kInternal");
    let program_node = pick_child(root, c"(program)".p());
    check_2!(program_node, c"program_node");
    let _cmp = matches!(program_node.source_type(), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"program_node->source_type() == v8::CpuProfileNode::kInternal");
    let unresolved_node = pick_child(root, c"(unresolved function)".p());
    check_2!(unresolved_node, c"unresolved_node");
    let _cmp = matches!(unresolved_node.source_type(), CpuProfileNodeSourceType::Unresolved);
    rt::check!(_cmp, v8_fatal, c"unresolved_node->source_type() == v8::CpuProfileNode::kUnresolved");
}

pub static REGISTER_TEST_NODE_SOURCE_TYPES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_node_source_types() {
    REGISTER_TEST_NODE_SOURCE_TYPES.p().construct(
        Some(test_node_source_types),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"NodeSourceTypes".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NODE_SOURCE_TYPES.p());
}

pub unsafe fn test_code_map_remove_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    instruction_stream_map.add_code(to_address(0x1000), entry, 0x100);
    check!(instruction_stream_map.remove_code(entry), c"instruction_stream_map.RemoveCode(entry)");
    check!(
        instruction_stream_map.find_entry(to_address(0x1000), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1000))"
    );
    // Test that when two entries share the same address, we remove only the
    // entry that we desired to.
    let colliding_entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let colliding_entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    instruction_stream_map.add_code(to_address(0x1000), colliding_entry1, 0x100);
    instruction_stream_map.add_code(to_address(0x1000), colliding_entry2, 0x100);
    check!(
        instruction_stream_map.remove_code(colliding_entry1),
        c"instruction_stream_map.RemoveCode(colliding_entry1)"
    );
    check_eq!(
        instruction_stream_map.find_entry(to_address(0x1000), Ptr::null()),
        colliding_entry2,
        c"instruction_stream_map.FindEntry(ToAddress(0x1000)) == colliding_entry2"
    );
    check!(
        instruction_stream_map.remove_code(colliding_entry2),
        c"instruction_stream_map.RemoveCode(colliding_entry2)"
    );
    check!(
        instruction_stream_map.find_entry(to_address(0x1000), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1000))"
    );
}

pub static REGISTER_TEST_CODE_MAP_REMOVE_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_remove_code() {
    REGISTER_TEST_CODE_MAP_REMOVE_CODE.p().construct(
        Some(test_code_map_remove_code),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CodeMapRemoveCode".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_REMOVE_CODE.p());
}

pub unsafe fn test_code_map_move_overlapping_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let colliding_entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"aaa\0")));
    let colliding_entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"bbb\0")));
    let after_entry = CodeEntryStorage::create::<4>(CodeTag::Function, Ptr::new(rt::literal(b"ccc\0")));
    instruction_stream_map.add_code(to_address(0x1400), colliding_entry1, 0x200);
    instruction_stream_map.add_code(to_address(0x1400), colliding_entry2, 0x200);
    instruction_stream_map.add_code(to_address(0x1800), after_entry, 0x200);
    check_eq!(
        colliding_entry1.instruction_start(),
        to_address(0x1400),
        c"colliding_entry1->instruction_start() == ToAddress(0x1400)"
    );
    check_eq!(
        colliding_entry2.instruction_start(),
        to_address(0x1400),
        c"colliding_entry2->instruction_start() == ToAddress(0x1400)"
    );
    check_eq!(
        after_entry.instruction_start(),
        to_address(0x1800),
        c"after_entry->instruction_start() == ToAddress(0x1800)"
    );
    check_2!(
        instruction_stream_map.find_entry(to_address(0x1400), Ptr::null()),
        c"instruction_stream_map.FindEntry(ToAddress(0x1400))"
    );
    check_eq!(
        instruction_stream_map.find_entry(to_address(0x1800), Ptr::null()),
        after_entry,
        c"instruction_stream_map.FindEntry(ToAddress(0x1800)) == after_entry"
    );
    instruction_stream_map.move_code(to_address(0x1400), to_address(0x1600));
    check!(
        instruction_stream_map.find_entry(to_address(0x1400), Ptr::null()).is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1400))"
    );
    check_2!(
        instruction_stream_map.find_entry(to_address(0x1600), Ptr::null()),
        c"instruction_stream_map.FindEntry(ToAddress(0x1600))"
    );
    check_eq!(
        instruction_stream_map.find_entry(to_address(0x1800), Ptr::null()),
        after_entry,
        c"instruction_stream_map.FindEntry(ToAddress(0x1800)) == after_entry"
    );
    check_eq!(
        colliding_entry1.instruction_start(),
        to_address(0x1600),
        c"colliding_entry1->instruction_start() == ToAddress(0x1600)"
    );
    check_eq!(
        colliding_entry2.instruction_start(),
        to_address(0x1600),
        c"colliding_entry2->instruction_start() == ToAddress(0x1600)"
    );
    check_eq!(
        after_entry.instruction_start(),
        to_address(0x1800),
        c"after_entry->instruction_start() == ToAddress(0x1800)"
    );
}

pub static REGISTER_TEST_CODE_MAP_MOVE_OVERLAPPING_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_move_overlapping_code() {
    REGISTER_TEST_CODE_MAP_MOVE_OVERLAPPING_CODE.p().construct(
        Some(test_code_map_move_overlapping_code),
        c"../../test/cctest/test-profile-generator.cc".p(),
        c"CodeMapMoveOverlappingCode".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_MOVE_OVERLAPPING_CODE.p());
}
