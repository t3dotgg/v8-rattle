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

use crate::imports::strcmp;
use crate::include::v8_profiler;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_function::Function;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_profiler::{
    CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSource, CpuProfilingLoggingMode, CpuProfilingMode,
    CpuProfilingNamingMode, CpuProfilingOptions, CpuProfilingResult, CpuProfilingStatus, DiscardedSamplesDelegate,
};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    Delete, allocator, default_delete, make_unique, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::span::span;
use crate::lib::vector::{ProfileStackTrace, VectorTask, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_2, check_eq, check_eq_2, check_eq_3, check_gt_4, cmp_eq_impl_8, cmp_eq_impl_i32_usize,
    cmp_eq_impl_mutrtcvoid, cmp_eq_impl_ptr_ptr, cmp_ne_impl_6, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::sn_print_f;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::profiler::cpu_profiler::{CpuProfiler, ProfilerEventsProcessor};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryCodeType, CodeEntryStorage, CpuProfile, CpuProfilesCollection,
    EMPTY_RESOURCE_NAME, InstructionStreamMap, LineAndColumn, ProfileNode, ProfileTree, SourcePositionTable,
};
use crate::src::profiler::symbolizer::{SymbolizedSample, Symbolizer};
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::cctest::cctest::{
    CcTest, CcTestExtensionId, LocalContext, TestPlatform, compile_run_str, v8_compile, v8_str,
};
use crate::test_::cctest::copies::src::base::logging::{
    cmp_eq_impl_cpu_profiling_status, cmp_eq_impl_source_type, cmp_eq_impl_usize_usize, cmp_ne_impl_lhs_cpu_profile,
};
use crate::test_::cctest::profiler_extension::{LAST_PROFILE, ProfilerExtension};

pub unsafe fn test_profile_node_find_or_add_child() {
    CcTest::initialize_vm();
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    let node = ProfileTree::root(tree);
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            c"aaa".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node1 = ProfileNode::find_or_add_child(
        node,
        &raw mut entry1,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node1, c"childNode1");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node1,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            c"bbb".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node2 = ProfileNode::find_or_add_child(
        node,
        &raw mut entry2,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node2, c"childNode2");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(child_node1, child_node2);
    rt::check!(_cmp, v8_fatal, c"childNode1 != childNode2");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node1,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node2,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry2,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode2 == node->FindOrAddChild(&entry2, LineAndColumn{})");
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            c"ccc".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node3 = ProfileNode::find_or_add_child(
        node,
        &raw mut entry3,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node3, c"childNode3");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(child_node1, child_node3);
    rt::check!(_cmp, v8_fatal, c"childNode1 != childNode3");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(child_node2, child_node3);
    rt::check!(_cmp, v8_fatal, c"childNode2 != childNode3");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node1,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node2,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry2,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode2 == node->FindOrAddChild(&entry2, LineAndColumn{})");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node3,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry3,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode3 == node->FindOrAddChild(&entry3, LineAndColumn{})");
}

pub static REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_find_or_add_child() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD.p(),
        Some(test_profile_node_find_or_add_child),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeFindOrAddChild".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD.p());
}

pub unsafe fn test_profile_node_find_or_add_child_with_line_number() {
    CcTest::initialize_vm();
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    let root = ProfileTree::root(tree);
    rt::scoped!(
        CodeEntry,
        a = CodeEntry::new(
            CodeTag::Function,
            c"a".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let a_node = ProfileNode::find_or_add_child(
        root,
        &raw mut a,
        LineAndColumn { line: -1, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    // a --(22)--> child1
    //   --(23)--> child1

    rt::scoped!(
        CodeEntry,
        child1 = CodeEntry::new(
            CodeTag::Function,
            c"child1".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child1_node = ProfileNode::find_or_add_child(
        a_node,
        &raw mut child1,
        LineAndColumn { line: 22, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child1_node, c"child1_node");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child1_node,
        ProfileNode::find_or_add_child(
            a_node,
            &raw mut child1,
            LineAndColumn { line: 22, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"child1_node == a_node->FindOrAddChild(&child1, LineAndColumn{22})");
    let child2_node = ProfileNode::find_or_add_child(
        a_node,
        &raw mut child1,
        LineAndColumn { line: 23, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child2_node, c"child2_node");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(child1_node, child2_node);
    rt::check!(_cmp, v8_fatal, c"child1_node != child2_node");
}

pub static REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_WITH_LINE_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_find_or_add_child_with_line_number() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_WITH_LINE_NUMBER.p(),
        Some(test_profile_node_find_or_add_child_with_line_number),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeFindOrAddChildWithLineNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_WITH_LINE_NUMBER.p());
}

pub unsafe fn test_profile_node_find_or_add_child_for_same_function() {
    CcTest::initialize_vm();
    let aaa: *const i8 = c"aaa".as_ptr();
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    let node = ProfileTree::root(tree);
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            aaa,
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let child_node1 = ProfileNode::find_or_add_child(
        node,
        &raw mut entry1,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(child_node1, c"childNode1");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node1,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    // The same function again.
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            aaa,
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node1,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry2,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode1 == node->FindOrAddChild(&entry2, LineAndColumn{})");
    // Now with a different security token.
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            aaa,
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        child_node1,
        ProfileNode::find_or_add_child(
            node,
            &raw mut entry3,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        ),
    );
    rt::check!(_cmp, v8_fatal, c"childNode1 == node->FindOrAddChild(&entry3, LineAndColumn{})");
}

pub static REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_FOR_SAME_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_find_or_add_child_for_same_function() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_FOR_SAME_FUNCTION.p(),
        Some(test_profile_node_find_or_add_child_for_same_function),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeFindOrAddChildForSameFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_FIND_OR_ADD_CHILD_FOR_SAME_FUNCTION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileTreeTestHelper {
    pub tree: *const ProfileTree,
}

impl ProfileTreeTestHelper {
    #[inline]
    pub unsafe fn new(tree: *const ProfileTree) -> Self { Self { tree } }

    #[inline]
    pub unsafe fn walk(
        this: *mut Self,
        entry1: *mut CodeEntry,
        entry2: *mut CodeEntry,
        entry3: *mut CodeEntry,
    ) -> *mut ProfileNode {
        let mut node = ProfileTree::root((*this).tree);
        node = ProfileNode::find_child(
            node,
            entry1,
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        );
        if node.is_null() {
            return std::ptr::null_mut::<ProfileNode>();
        }
        if !entry2.is_null() {
            node = ProfileNode::find_child(
                node,
                entry2,
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
            );
            if node.is_null() {
                return std::ptr::null_mut::<ProfileNode>();
            }
        }
        if !entry3.is_null() {
            node = ProfileNode::find_child(
                node,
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
            c"aaa".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            c"bbb".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            c"ccc".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    let mut helper = ProfileTreeTestHelper::new(tree);
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry1)"
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry2)"
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry3)"
    );
    let mut path: [*mut CodeEntry; 8] = [
        std::ptr::null_mut::<CodeEntry>(),
        &raw mut entry3,
        std::ptr::null_mut::<CodeEntry>(),
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
    ];
    rt::scoped!(
        vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        path_vec = vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::with_first_first::<
            *mut *mut CodeEntry,
            *mut *mut CodeEntry,
        >(
            &raw mut path as *mut *mut CodeEntry, (&raw mut path as *mut *mut CodeEntry).add(arraysize!(path))
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &raw const path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry2)"
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry3)"
    );
    let node1 = ProfileTreeTestHelper::walk(
        &raw mut helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node1, c"node1");
    check_eq_2!(0, ProfileNode::self_ticks(node1), c"0u == node1->self_ticks()");
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry1, &entry1)"
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry1, &entry3)"
    );
    let node2 = ProfileTreeTestHelper::walk(
        &raw mut helper,
        &raw mut entry1,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node2, c"node2");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(node1, node2);
    rt::check!(_cmp, v8_fatal, c"node1 != node2");
    check_eq_2!(0, ProfileNode::self_ticks(node2), c"0u == node2->self_ticks()");
    check!(
        ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry1).is_null(),
        c"!helper.Walk(&entry1, &entry2, &entry1)"
    );
    check!(
        ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry2).is_null(),
        c"!helper.Walk(&entry1, &entry2, &entry2)"
    );
    let node3 = ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry3);
    check_2!(node3, c"node3");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(node1, node3);
    rt::check!(_cmp, v8_fatal, c"node1 != node3");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(node2, node3);
    rt::check!(_cmp, v8_fatal, c"node2 != node3");
    check_eq_2!(1, ProfileNode::self_ticks(node3), c"1u == node3->self_ticks()");
    ProfileTree::add_path_from_end(
        tree,
        &raw const path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        node1,
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"node1 == helper.Walk(&entry1)");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        node2,
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"node2 == helper.Walk(&entry1, &entry2)");
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        node3,
        ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry3),
    );
    rt::check!(_cmp, v8_fatal, c"node3 == helper.Walk(&entry1, &entry2, &entry3)");
    check_eq_2!(0, ProfileNode::self_ticks(node1), c"0u == node1->self_ticks()");
    check_eq_2!(0, ProfileNode::self_ticks(node2), c"0u == node2->self_ticks()");
    check_eq_2!(2, ProfileNode::self_ticks(node3), c"2u == node3->self_ticks()");
    let mut path2: [*mut CodeEntry; 3] = [&raw mut entry2, &raw mut entry2, &raw mut entry1];
    rt::scoped!(
        vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        path2_vec = vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::with_first_first::<
            *mut *mut CodeEntry,
            *mut *mut CodeEntry,
        >(
            &raw mut path2 as *mut *mut CodeEntry,
            (&raw mut path2 as *mut *mut CodeEntry).add(arraysize!(path2))
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &raw const path2_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry2)"
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry3)"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        node1,
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"node1 == helper.Walk(&entry1)");
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry1, &entry1)"
    );
    check!(
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        c"!helper.Walk(&entry1, &entry3)"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        node2,
        ProfileTreeTestHelper::walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"node2 == helper.Walk(&entry1, &entry2)");
    check!(
        ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry1).is_null(),
        c"!helper.Walk(&entry1, &entry2, &entry1)"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<ProfileNode>(
        node3,
        ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry3),
    );
    rt::check!(_cmp, v8_fatal, c"node3 == helper.Walk(&entry1, &entry2, &entry3)");
    check_eq_2!(2, ProfileNode::self_ticks(node3), c"2u == node3->self_ticks()");
    let node4 = ProfileTreeTestHelper::walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry2);
    check_2!(node4, c"node4");
    let _cmp = cmp_ne_impl_6::<ProfileNode>(node3, node4);
    rt::check!(_cmp, v8_fatal, c"node3 != node4");
    check_eq_2!(1, ProfileNode::self_ticks(node4), c"1u == node4->self_ticks()");
}

pub static REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_tree_add_path_from_end() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END.p(),
        Some(test_profile_tree_add_path_from_end),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileTreeAddPathFromEnd".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
            c"a".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        b = CodeEntry::new(
            CodeTag::Function,
            c"b".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::scoped!(
        CodeEntry,
        c = CodeEntry::new(
            CodeTag::Function,
            c"c".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    rt::scoped!(
        ProfileStackTrace,
        path = ProfileStackTrace::from_initializer_list(initializer_list::of(&[
            CodeEntryAndPosition {
                code_entry: &raw mut c,
                line_and_column: LineAndColumn { line: 5, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
            },
            CodeEntryAndPosition {
                code_entry: &raw mut b,
                line_and_column: LineAndColumn { line: 3, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
            },
            CodeEntryAndPosition {
                code_entry: &raw mut a,
                line_and_column: LineAndColumn { line: 1, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
            }
        ]))
    );
    ProfileTree::add_path_from_end_profile_stack_trace(
        tree,
        &raw const path,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
        CpuProfilingMode::CallerLineNumbers,
    );
    let a_node = ProfileNode::find_child(
        ProfileTree::root(tree),
        &raw mut a,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    ProfileTree::print(tree);
    check_2!(a_node, c"a_node");
    let b_node = ProfileNode::find_child(
        a_node,
        &raw mut b,
        LineAndColumn { line: 1, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(b_node, c"b_node");
    let c_node = ProfileNode::find_child(
        b_node,
        &raw mut c,
        LineAndColumn { line: 3, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(c_node, c"c_node");
}

pub static REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END_WITH_LINE_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_tree_add_path_from_end_with_line_numbers() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END_WITH_LINE_NUMBERS.p(),
        Some(test_profile_tree_add_path_from_end_with_line_numbers),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileTreeAddPathFromEndWithLineNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_TREE_ADD_PATH_FROM_END_WITH_LINE_NUMBERS.p());
}

pub unsafe fn test_profile_tree_calculate_total_ticks() {
    CcTest::initialize_vm();
    rt::object!(empty_tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    check_eq_2!(0, ProfileNode::self_ticks(ProfileTree::root(empty_tree)), c"0u == empty_tree.root()->self_ticks()");
    ProfileNode::increment_self_ticks(ProfileTree::root(empty_tree));
    check_eq_2!(1, ProfileNode::self_ticks(ProfileTree::root(empty_tree)), c"1u == empty_tree.root()->self_ticks()");
    rt::scoped!(
        CodeEntry,
        entry1 = CodeEntry::new(
            CodeTag::Function,
            c"aaa".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let mut e1_path: [*mut CodeEntry; 1] = [&raw mut entry1];
    rt::scoped!(
        vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        e1_path_vec = vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::with_first_first::<
            *mut *mut CodeEntry,
            *mut *mut CodeEntry,
        >(
            &raw mut e1_path as *mut *mut CodeEntry,
            (&raw mut e1_path as *mut *mut CodeEntry).add(arraysize!(e1_path))
        )
    );
    rt::object!(
        single_child_tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>())
    );
    ProfileTree::add_path_from_end(
        single_child_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileNode::increment_self_ticks(ProfileTree::root(single_child_tree));
    check_eq_2!(
        1,
        ProfileNode::self_ticks(ProfileTree::root(single_child_tree)),
        c"1u == single_child_tree.root()->self_ticks()"
    );
    let mut single_child_helper = ProfileTreeTestHelper::new(single_child_tree);
    let mut node1 = ProfileTreeTestHelper::walk(
        &raw mut single_child_helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node1, c"node1");
    check_eq_2!(
        1,
        ProfileNode::self_ticks(ProfileTree::root(single_child_tree)),
        c"1u == single_child_tree.root()->self_ticks()"
    );
    check_eq_2!(1, ProfileNode::self_ticks(node1), c"1u == node1->self_ticks()");
    rt::scoped!(
        CodeEntry,
        entry2 = CodeEntry::new(
            CodeTag::Function,
            c"bbb".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let mut e2_e1_path: [*mut CodeEntry; 2] = [&raw mut entry2, &raw mut entry1];
    rt::scoped!(
        vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        e2_e1_path_vec = vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::with_first_first::<
            *mut *mut CodeEntry,
            *mut *mut CodeEntry,
        >(
            &raw mut e2_e1_path as *mut *mut CodeEntry,
            (&raw mut e2_e1_path as *mut *mut CodeEntry).add(arraysize!(e2_e1_path))
        )
    );
    rt::object!(flat_tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    let mut flat_helper = ProfileTreeTestHelper::new(flat_tree);
    ProfileTree::add_path_from_end(
        flat_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        flat_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        flat_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        flat_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        flat_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    // Results in {root,0,0} -> {entry1,0,2} -> {entry2,0,3}
    check_eq_2!(0, ProfileNode::self_ticks(ProfileTree::root(flat_tree)), c"0u == flat_tree.root()->self_ticks()");
    node1 = ProfileTreeTestHelper::walk(
        &raw mut flat_helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node1, c"node1");
    check_eq_2!(2, ProfileNode::self_ticks(node1), c"2u == node1->self_ticks()");
    let mut node2 = ProfileTreeTestHelper::walk(
        &raw mut flat_helper,
        &raw mut entry1,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node2, c"node2");
    check_eq_2!(3, ProfileNode::self_ticks(node2), c"3u == node2->self_ticks()");
    // Must calculate {root,5,0} -> {entry1,5,2} -> {entry2,3,3}
    check_eq_2!(0, ProfileNode::self_ticks(ProfileTree::root(flat_tree)), c"0u == flat_tree.root()->self_ticks()");
    check_eq_2!(2, ProfileNode::self_ticks(node1), c"2u == node1->self_ticks()");
    let mut e2_path: [*mut CodeEntry; 1] = [&raw mut entry2];
    rt::scoped!(
        vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        e2_path_vec = vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::with_first_first::<
            *mut *mut CodeEntry,
            *mut *mut CodeEntry,
        >(
            &raw mut e2_path as *mut *mut CodeEntry,
            (&raw mut e2_path as *mut *mut CodeEntry).add(arraysize!(e2_path))
        )
    );
    rt::scoped!(
        CodeEntry,
        entry3 = CodeEntry::new(
            CodeTag::Function,
            c"ccc".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    let mut e3_path: [*mut CodeEntry; 1] = [&raw mut entry3];
    rt::scoped!(
        vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        e3_path_vec = vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::with_first_first::<
            *mut *mut CodeEntry,
            *mut *mut CodeEntry,
        >(
            &raw mut e3_path as *mut *mut CodeEntry,
            (&raw mut e3_path as *mut *mut CodeEntry).add(arraysize!(e3_path))
        )
    );
    rt::object!(wide_tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    let mut wide_helper = ProfileTreeTestHelper::new(wide_tree);
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e2_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e2_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e2_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    // Results in            -> {entry1,0,2} -> {entry2,0,1}
    //            {root,0,0} -> {entry2,0,3}
    //                       -> {entry3,0,4}
    check_eq_2!(0, ProfileNode::self_ticks(ProfileTree::root(wide_tree)), c"0u == wide_tree.root()->self_ticks()");
    node1 = ProfileTreeTestHelper::walk(
        &raw mut wide_helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node1, c"node1");
    check_eq_2!(2, ProfileNode::self_ticks(node1), c"2u == node1->self_ticks()");
    let node1_2 = ProfileTreeTestHelper::walk(
        &raw mut wide_helper,
        &raw mut entry1,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node1_2, c"node1_2");
    check_eq_2!(1, ProfileNode::self_ticks(node1_2), c"1u == node1_2->self_ticks()");
    node2 = ProfileTreeTestHelper::walk(
        &raw mut wide_helper,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node2, c"node2");
    check_eq_2!(3, ProfileNode::self_ticks(node2), c"3u == node2->self_ticks()");
    let node3 = ProfileTreeTestHelper::walk(
        &raw mut wide_helper,
        &raw mut entry3,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    check_2!(node3, c"node3");
    check_eq_2!(4, ProfileNode::self_ticks(node3), c"4u == node3->self_ticks()");
    // Calculates             -> {entry1,3,2} -> {entry2,1,1}
    //            {root,10,0} -> {entry2,3,3}
    //                        -> {entry3,4,4}
    check_eq_2!(0, ProfileNode::self_ticks(ProfileTree::root(wide_tree)), c"0u == wide_tree.root()->self_ticks()");
    check_eq_2!(2, ProfileNode::self_ticks(node1), c"2u == node1->self_ticks()");
    check_eq_2!(1, ProfileNode::self_ticks(node1_2), c"1u == node1_2->self_ticks()");
    check_eq_2!(3, ProfileNode::self_ticks(node2), c"3u == node2->self_ticks()");
    check_eq_2!(4, ProfileNode::self_ticks(node3), c"4u == node3->self_ticks()");
}

pub static REGISTER_TEST_PROFILE_TREE_CALCULATE_TOTAL_TICKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_tree_calculate_total_ticks() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_TREE_CALCULATE_TOTAL_TICKS.p(),
        Some(test_profile_tree_calculate_total_ticks),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileTreeCalculateTotalTicks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_TREE_CALCULATE_TOTAL_TICKS.p());
}

#[inline]
pub unsafe fn to_address(n: i32) -> usize { n as usize }

#[inline]
pub unsafe fn to_pointer(n: i32) -> *mut rt::c_void { n as usize as *mut rt::c_void }

pub unsafe fn test_code_map_add_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"bbb\0"));
    let entry3 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"ccc\0"));
    let entry4 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"ddd\0"));
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1500), entry1, 0x200);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1700), entry2, 0x100);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1900), entry3, 0x50);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1950), entry4, 0x10);
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, 0, std::ptr::null_mut::<usize>()).is_null(),
        c"!instruction_stream_map.FindEntry(0)"
    );
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1500 - 1), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500 - 1))"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry1,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1500), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry1,
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1500 + 0x100),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500 + 0x100))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry1,
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1500 + 0x200 - 1),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500 + 0x200 - 1))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry2,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1700), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry2,
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1700 + 0x50),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x50))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry2,
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1700 + 0x100 - 1),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x100 - 1))");
    check!(
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1700 + 0x100),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x100))"
    );
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1900 - 1), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1900 - 1))"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry3,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1900), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry3 == instruction_stream_map.FindEntry(ToAddress(0x1900))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry3,
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1900 + 0x28),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"entry3 == instruction_stream_map.FindEntry(ToAddress(0x1900 + 0x28))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry4,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1950), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry4,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1950 + 7), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x7))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry4,
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1950 + 0x10 - 1),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x10 - 1))");
    check!(
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            to_address(0x1950 + 0x10),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x10))"
    );
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(-1), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0xFFFFFFFF))"
    );
}

pub static REGISTER_TEST_CODE_MAP_ADD_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_add_code() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_ADD_CODE.p(),
        Some(test_code_map_add_code),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapAddCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_ADD_CODE.p());
}

pub unsafe fn test_code_map_move_and_delete_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"bbb\0"));
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1500), entry1, 0x200);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1700), entry2, 0x100);
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry1,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1500), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500))");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry2,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1700), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700))");
    InstructionStreamMap::move_code(instruction_stream_map, to_address(0x1500), to_address(0x1700)); // Deprecate bbb.
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1500), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        entry1,
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1700), std::ptr::null_mut::<usize>()),
    );
    rt::check!(_cmp, v8_fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1700))");
}

pub static REGISTER_TEST_CODE_MAP_MOVE_AND_DELETE_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_move_and_delete_code() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_MOVE_AND_DELETE_CODE.p(),
        Some(test_code_map_move_and_delete_code),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapMoveAndDeleteCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_MOVE_AND_DELETE_CODE.p());
}

pub unsafe fn test_code_map_clear() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"bbb\0"));
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1500), entry1, 0x200);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1700), entry2, 0x100);
    InstructionStreamMap::clear(instruction_stream_map);
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1500), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1700), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1700))"
    );
    // Check that Clear() doesn't cause issues if called twice.
    InstructionStreamMap::clear(instruction_stream_map);
}

pub static REGISTER_TEST_CODE_MAP_CLEAR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_clear() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_CLEAR.p(),
        Some(test_code_map_clear),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapClear".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
        let this = Self { old_flag_prof_browser_mode: V8_FLAGS.prof_browser_mode.to_bool() };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof_browser_mode, false);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof_browser_mode, (*this).old_flag_prof_browser_mode);
    }
}

impl rt::Destroy for TestSetup {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSetup) { TestSetup::destroy(this) }
}

pub unsafe fn test_symbolize_tick_sample() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"bbb\0"));
    let entry3 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"ccc\0"));
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1500), entry1, 0x200);
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1700), entry2, 0x100);
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1900), entry3, 0x50);
    // We are building the following calls tree:
    //      -> aaa         - sample1
    //  aaa -> bbb -> ccc  - sample2
    //      -> ccc -> aaa  - sample3
    rt::local!(sample1 = TickSample::construct());
    (*sample1).pc = to_pointer(0x1600);
    (*sample1).tos = to_pointer(0x1500);
    (*sample1).stack[0] = to_pointer(0x1510);
    (*sample1).frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = Symbolizer::symbolize_tick_sample(symbolizer, sample1));
    let stack_trace = &raw mut (*symbolized).stack_trace;
    let _cmp = cmp_eq_impl_i32_usize(2, ProfileStackTrace::size(stack_trace));
    rt::check!(_cmp, v8_fatal, c"2 == stack_trace.size()");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry1, (*ProfileStackTrace::index_mut(stack_trace, 0)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry1 == stack_trace[0].code_entry");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry1, (*ProfileStackTrace::index_mut(stack_trace, 1)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry1 == stack_trace[1].code_entry");
    rt::local!(sample2 = TickSample::construct());
    (*sample2).pc = to_pointer(0x1925);
    (*sample2).tos = to_pointer(0x1900);
    (*sample2).stack[0] = to_pointer(0x1780);
    (*sample2).stack[1] = to_pointer(0x10000); // non-existent.
    (*sample2).stack[2] = to_pointer(0x1620);
    (*sample2).frames_count = 3;
    {
        rt::temp!(t, SymbolizedSample);
        Symbolizer::symbolize_tick_sample(t.p(), symbolizer, sample2);
        SymbolizedSample::assign_move(symbolized, t.live());
    }
    ProfileStackTrace::assign_x(stack_trace, &raw const (*symbolized).stack_trace);
    let _cmp = cmp_eq_impl_i32_usize(4, ProfileStackTrace::size(stack_trace));
    rt::check!(_cmp, v8_fatal, c"4 == stack_trace.size()");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry3, (*ProfileStackTrace::index_mut(stack_trace, 0)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry3 == stack_trace[0].code_entry");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry2, (*ProfileStackTrace::index_mut(stack_trace, 1)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry2 == stack_trace[1].code_entry");
    let _cmp = cmp_eq_impl_mutrtcvoid::<CodeEntry>(
        std::ptr::null_mut::<rt::c_void>(),
        (*ProfileStackTrace::index_mut(stack_trace, 2)).code_entry,
    );
    rt::check!(_cmp, v8_fatal, c"nullptr == stack_trace[2].code_entry");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry1, (*ProfileStackTrace::index_mut(stack_trace, 3)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry1 == stack_trace[3].code_entry");
    rt::local!(sample3 = TickSample::construct());
    (*sample3).pc = to_pointer(0x1510);
    (*sample3).tos = to_pointer(0x1500);
    (*sample3).stack[0] = to_pointer(0x1910);
    (*sample3).stack[1] = to_pointer(0x1610);
    (*sample3).frames_count = 2;
    {
        rt::temp!(t, SymbolizedSample);
        Symbolizer::symbolize_tick_sample(t.p(), symbolizer, sample3);
        SymbolizedSample::assign_move(symbolized, t.live());
    }
    ProfileStackTrace::assign_x(stack_trace, &raw const (*symbolized).stack_trace);
    let _cmp = cmp_eq_impl_i32_usize(3, ProfileStackTrace::size(stack_trace));
    rt::check!(_cmp, v8_fatal, c"3 == stack_trace.size()");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry1, (*ProfileStackTrace::index_mut(stack_trace, 0)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry1 == stack_trace[0].code_entry");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry3, (*ProfileStackTrace::index_mut(stack_trace, 1)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry3 == stack_trace[1].code_entry");
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(entry1, (*ProfileStackTrace::index_mut(stack_trace, 2)).code_entry);
    rt::check!(_cmp, v8_fatal, c"entry1 == stack_trace[2].code_entry");
}

pub static REGISTER_TEST_SYMBOLIZE_TICK_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_symbolize_tick_sample() {
    CcTest::construct(
        REGISTER_TEST_SYMBOLIZE_TICK_SAMPLE.p(),
        Some(test_symbolize_tick_sample),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"SymbolizeTickSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SYMBOLIZE_TICK_SAMPLE.p());
}

pub unsafe fn check_node_ids(node: *const ProfileNode, expected_id: *mut u32) {
    let v = *expected_id;
    *expected_id = v.wrapping_add(1);
    let _cmp = cmp_eq_impl_8(v, ProfileNode::id(node));
    rt::check!(_cmp, v8_fatal, c"(*expectedId)++ == node->id()");
    let range = ProfileNode::children(node);
    let mut begin = vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::begin(range);
    let end = vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::end(range);
    while !eq_wrap_iter_wrap_iter::<*mut ProfileNode>(begin, end) {
        let child = *begin.deref() as *const ProfileNode;
        check_node_ids(child, expected_id);
        __wrap_iter::<*const *mut ProfileNode>::inc(&raw mut begin);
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
    CpuProfilesCollection::set_cpu_profiler(profiles, profiler);
    let id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        )
        .id
    };
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"bbb\0"));
    let entry3 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"ccc\0"));
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1500), entry1, 0x200);
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1700), entry2, 0x100);
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1900), entry3, 0x50);
    // We are building the following calls tree:
    //                    -> aaa #3           - sample1
    // (root)#1 -> aaa #2 -> bbb #4 -> ccc #5 - sample2
    //                    -> ccc #6 -> aaa #7 - sample3
    rt::local!(sample1 = TickSample::construct());
    (*sample1).timestamp = TimeTicks::now();
    (*sample1).pc = to_pointer(0x1600);
    (*sample1).stack[0] = to_pointer(0x1510);
    (*sample1).frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = Symbolizer::symbolize_tick_sample(symbolizer, sample1));
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        (*sample1).timestamp,
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_v_i32(1),
        std::ptr::null_mut::<rt::c_void>(),
    );
    rt::local!(sample2 = TickSample::construct());
    (*sample2).timestamp = TimeTicks::now();
    (*sample2).pc = to_pointer(0x1925);
    (*sample2).stack[0] = to_pointer(0x1780);
    (*sample2).stack[1] = to_pointer(0x10000); // non-existent.
    (*sample2).stack[2] = to_pointer(0x1620);
    (*sample2).frames_count = 3;
    {
        rt::temp!(t, SymbolizedSample);
        Symbolizer::symbolize_tick_sample(t.p(), symbolizer, sample2);
        SymbolizedSample::assign_move(symbolized, t.live());
    }
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        (*sample2).timestamp,
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_v_i32(2),
        std::ptr::null_mut::<rt::c_void>(),
    );
    rt::local!(sample3 = TickSample::construct());
    (*sample3).timestamp = TimeTicks::now();
    (*sample3).pc = to_pointer(0x1510);
    (*sample3).stack[0] = to_pointer(0x1910);
    (*sample3).stack[1] = to_pointer(0x1610);
    (*sample3).frames_count = 2;
    {
        rt::temp!(t, SymbolizedSample);
        Symbolizer::symbolize_tick_sample(t.p(), symbolizer, sample3);
        SymbolizedSample::assign_move(symbolized, t.live());
    }
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        (*sample3).timestamp,
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_v_i32(3),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let profile = CpuProfilesCollection::stop_profiling(profiles, id);
    let mut node_id: u32 = 1;
    check_node_ids(ProfileTree::root(CpuProfile::top_down(profile)), &raw mut node_id);
    check_eq_2!(7, node_id.wrapping_sub(1), c"7u == nodeId - 1");
    check_eq!(3, CpuProfile::samples_count(profile), c"3 == profile->samples_count()");
    let mut expected_id: [u32; 3] = [3, 5, 7];
    for i in 0..3i32 {
        check_eq_2!(
            *(&raw mut expected_id as *mut u32).offset(i as isize),
            ProfileNode::id((*CpuProfile::sample(profile, i)).node),
            c"expected_id[i] == profile->sample(i).node->id()"
        );
        let _cmp = cmp_eq_impl_usize_usize(
            *(EXPECTED_TRACE_ID.p() as *const usize).offset(i as isize),
            &raw const (*CpuProfile::sample(profile, i)).trace_id,
        );
        rt::check!(_cmp, v8_fatal, c"expected_trace_id[i] == profile->sample(i).trace_id");
    }
}

pub static REGISTER_TEST_SAMPLE_IDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_ids() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_IDS.p(),
        Some(test_sample_ids),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"SampleIds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    CpuProfilesCollection::set_cpu_profiler(profiles, profiler);
    let result: CpuProfilingResult = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        )
    };
    let _cmp = cmp_eq_impl_cpu_profiling_status(result.status, CpuProfilingStatus::Started);
    rt::check!(_cmp, v8_fatal, c"result.status == CpuProfilingStatus::kStarted");
    let profile = CpuProfilesCollection::stop_profiling(profiles, result.id);
    let _cmp = cmp_ne_impl_lhs_cpu_profile(profile, std::ptr::null_mut::<rt::c_void>());
    rt::check!(_cmp, v8_fatal, c"profile != nullptr");
}

pub static REGISTER_TEST_SAMPLE_IDS_STOP_PROFILING_BY_PROFILER_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_ids_stop_profiling_by_profiler_id() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_IDS_STOP_PROFILING_BY_PROFILER_ID.p(),
        Some(test_sample_ids_stop_profiling_by_profiler_id),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"SampleIds_StopProfilingByProfilerId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    CpuProfilesCollection::set_cpu_profiler(collection, profiler);
    let profile_result: CpuProfilingResult = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        CpuProfilesCollection::start_profiling(
            collection,
            std::ptr::null::<i8>(),
            t.live(),
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        )
    };
    let _cmp = cmp_eq_impl_cpu_profiling_status(CpuProfilingStatus::Started, profile_result.status);
    rt::check!(_cmp, v8_fatal, c"CpuProfilingStatus::kStarted == profile_result.status");
    let _cmp = cmp_eq_impl_cpu_profiling_status(
        CpuProfilingStatus::AlreadyStarted,
        CpuProfilesCollection::start_profiling_for_testing(collection, profile_result.id).status,
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"CpuProfilingStatus::kAlreadyStarted == collection.StartProfilingForTesting(profile_result.id).status"
    );
    CpuProfilesCollection::stop_profiling(collection, profile_result.id);
}

pub static REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profiles_collection_duplicate_id() {
    CcTest::construct(
        REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_ID.p(),
        Some(test_cpu_profiles_collection_duplicate_id),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CpuProfilesCollectionDuplicateId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    CpuProfilesCollection::set_cpu_profiler(collection, profiler);
    let profile_result: CpuProfilingResult = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            collection,
            c"duplicate".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        )
    };
    let _cmp = cmp_eq_impl_cpu_profiling_status(CpuProfilingStatus::Started, profile_result.status);
    rt::check!(_cmp, v8_fatal, c"CpuProfilingStatus::kStarted == profile_result.status");
    let _cmp: bool = {
        rt::temp!(t, CpuProfilingOptions);
        cmp_eq_impl_cpu_profiling_status(
            CpuProfilingStatus::AlreadyStarted,
            CpuProfilesCollection::start_profiling(
                collection,
                c"duplicate".as_ptr(),
                {
                    CpuProfilingOptions::construct(
                        t.p(),
                        CpuProfilingMode::LeafNodeLineNumbers,
                        CpuProfilingOptions::NO_SAMPLE_LIMIT,
                        0,
                        MaybeLocal::<Context>::new(),
                        CpuProfileSource::Unspecified,
                    );
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            )
            .status,
        )
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"CpuProfilingStatus::kAlreadyStarted == collection.StartProfiling(\"duplicate\").status"
    );
    CpuProfilesCollection::stop_profiling(collection, profile_result.id);
}

pub static REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_TITLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profiles_collection_duplicate_title() {
    CcTest::construct(
        REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_TITLE.p(),
        Some(test_cpu_profiles_collection_duplicate_title),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CpuProfilesCollectionDuplicateTitle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILES_COLLECTION_DUPLICATE_TITLE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateImpl {
    pub base: DiscardedSamplesDelegate,
}

impl DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self { base: DiscardedSamplesDelegate::new_copy(&raw const (*other).base) };
        this.base.vptr = rt::table!(DISCARDED_SAMPLES_DELEGATE_IMPL_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DiscardedSamplesDelegateImplVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiscardedSamplesDelegate::destroy(this as *mut DiscardedSamplesDelegate); }
}

rt::forward!(DiscardedSamplesDelegateImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DiscardedSamplesDelegate::new() };
        this.base.vptr = rt::table!(DISCARDED_SAMPLES_DELEGATE_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn notify(this: *mut Self) {
        check_gt_4!(DiscardedSamplesDelegate::get_id(this as *const DiscardedSamplesDelegate), 0, c"GetId() > 0");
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
    unsafe fn destroy(this: *mut DiscardedSamplesDelegateImpl) { DiscardedSamplesDelegateImpl::destroy(this) }
}

pub static DISCARDED_SAMPLES_DELEGATE_IMPL_VTABLE: rt::Const<(rt::VTable<DiscardedSamplesDelegateImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardedSamplesDelegateImplVtable {
            destroy: DiscardedSamplesDelegateImpl::destroy,
            delete: |p0| unsafe {
                DiscardedSamplesDelegateImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            notify: DiscardedSamplesDelegateImpl::notify,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: TestPlatform,
    pub mock_task_runner: shared_ptr<MockPlatformMockTaskRunner>,
}

impl MockPlatform {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockPlatformVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<MockPlatformMockTaskRunner>>::destroy(&raw mut (*this).mock_task_runner);
        TestPlatform::destroy(this as *mut TestPlatform);
    }
}

rt::forward!(MockPlatform as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformMockTaskRunner {
    pub base: TaskRunner,
    pub posted_count: i32,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
    pub tasks: VectorTask,
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        p2: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        VectorTask::push_back(&raw mut (*this).tasks, &raw mut task);
        (*this).posted_count = (*this).posted_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        p3: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unique_ptr::<Task, default_delete<Task>>::assign_move::<(), (), ()>(&raw mut (*this).task, &raw mut task);
        (*this).delay = delay_in_seconds;
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        p2: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { false }

    /// The runner supports non-nestable tasks (as that's required by cctests)
    /// but they are never executed.
    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn posted_count(this: *mut Self) -> i32 { (*this).posted_count }

    #[inline]
    pub unsafe fn clear_tasks(this: *mut Self) {
        VectorTask::clear_2(&raw mut (*this).tasks);
        unique_ptr::<Task, default_delete<Task>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).task,
            std::ptr::null_mut::<Task>(),
        );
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
            mock_task_runner: <shared_ptr<MockPlatformMockTaskRunner>>::with_p::<
                unique_ptr<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>>,
                MockPlatformMockTaskRunner,
                shared_ptr_shared_ptr_default_delete<MockPlatformMockTaskRunner, MockPlatformMockTaskRunner>,
            >(rt::new_at(
                rt::operator_new(size_of::<MockPlatformMockTaskRunner>()) as *mut MockPlatformMockTaskRunner,
                MockPlatformMockTaskRunner::new(),
            )),
        };
        this.base.base.vptr = rt::table!(MOCK_PLATFORM_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        p1: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_shared_ptr_copy::<MockPlatformMockTaskRunner>((*this).mock_task_runner)
    }

    #[inline]
    pub unsafe fn posted_count(this: *mut Self) -> i32 {
        MockPlatformMockTaskRunner::posted_count((*this).mock_task_runner.arrow())
    }

    #[inline]
    pub unsafe fn clear_tasks(this: *mut Self) {
        MockPlatformMockTaskRunner::clear_tasks((*this).mock_task_runner.arrow());
    }
}

impl MockPlatformMockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TaskRunner::new(),
            posted_count: 0,
            delay: -1.0,
            task: unique_ptr::<Task, default_delete<Task>>::new(),
            tasks: VectorTask::new(),
        };
        this.base.vptr = rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const MockPlatformMockTaskRunnerVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE);
        VectorTask::destroy_2(&raw mut (*this).tasks);
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), ()>(&raw mut (*this).task);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

pub static MOCK_PLATFORM_MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockPlatformMockTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockPlatformMockTaskRunnerVtable {
            idle_tasks_enabled: MockPlatformMockTaskRunner::idle_tasks_enabled,
            non_nestable_tasks_enabled: MockPlatformMockTaskRunner::non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled: MockPlatformMockTaskRunner::non_nestable_delayed_tasks_enabled,
            destroy: MockPlatformMockTaskRunner::destroy,
            delete: |p0| unsafe {
                MockPlatformMockTaskRunner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            post_task_impl: |p0, p1, p2| unsafe {
                MockPlatformMockTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                TaskRunner::post_non_nestable_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2)
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                MockPlatformMockTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                TaskRunner::post_non_nestable_delayed_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
            },
            post_idle_task_impl: |p0, p1, p2| unsafe {
                MockPlatformMockTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
            },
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
    type_info: std::ptr::null(),
    slots: MockPlatformVtable {
        destroy: MockPlatform::destroy,
        delete: |p0| unsafe {
            MockPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: |p0| unsafe { TestPlatform::get_page_allocator(p0 as *mut TestPlatform) },
        get_thread_isolated_allocator: |p0| unsafe {
            TestPlatform::get_thread_isolated_allocator(p0 as *mut TestPlatform)
        },
        get_zero_segment_size: |p0| unsafe { Platform::get_zero_segment_size(p0 as *mut Platform) },
        on_critical_memory_pressure: |p0| unsafe { TestPlatform::on_critical_memory_pressure(p0 as *mut TestPlatform) },
        number_of_worker_threads: |p0| unsafe { TestPlatform::number_of_worker_threads(p0 as *mut TestPlatform) },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            MockPlatform::get_foreground_task_runner(p0, p1, TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { TestPlatform::idle_tasks_enabled(p0 as *mut TestPlatform, p1) },
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe {
            TestPlatform::monotonically_increasing_time(p0 as *mut TestPlatform)
        },
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: |p0| unsafe { TestPlatform::current_clock_time_millis(p0 as *mut TestPlatform) },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
        get_tracing_controller: |p0| unsafe { TestPlatform::get_tracing_controller(p0 as *mut TestPlatform) },
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            TestPlatform::create_job_impl(p0 as *mut TestPlatform, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            TestPlatform::post_task_on_worker_thread_impl(
                p0 as *mut TestPlatform,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            TestPlatform::post_delayed_task_on_worker_thread_impl(
                p0 as *mut TestPlatform,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                p4,
            )
        },
    },
},));

rt::forward!(MockPlatformMockTaskRunner as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockPlatform, default_delete<MockPlatform>>,
            MockPlatform,
        >(
            &mut rt::scoped(make_unique::<MockPlatform, unique_ptr<MockPlatform, default_delete<MockPlatform>>>(
                MockPlatform::new(),
            ))
            .0,
        )
    }
}

pub unsafe fn test_max_samples_callback(platform: *mut MockPlatform) {
    let isolate = CcTest::i_isolate();
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    CpuProfilesCollection::set_cpu_profiler(profiles, profiler);
    rt::scoped!(unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>, impl_ = make_unique::<DiscardedSamplesDelegateImpl, unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>>(DiscardedSamplesDelegateImpl::new_move(&mut rt::scoped(DiscardedSamplesDelegateImpl::new()).0)));
    let id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    1,
                    1,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_unique_ptr::<
                unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>,
                DiscardedSamplesDelegateImpl,
            >(&raw mut impl_),
        )
        .id
    };
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    rt::local!(sample1 = TickSample::construct());
    (*sample1).timestamp = TimeTicks::now();
    (*sample1).pc = to_pointer(0x1600);
    (*sample1).stack[0] = to_pointer(0x1510);
    (*sample1).frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = Symbolizer::symbolize_tick_sample(symbolizer, sample1));
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        (*sample1).timestamp,
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        std::ptr::null_mut::<rt::c_void>(),
    );
    check_eq!(0, MockPlatform::posted_count(platform), c"0 == platform.posted_count()");
    rt::local!(sample2 = TickSample::construct());
    (*sample2).timestamp = TimeTicks::now();
    (*sample2).pc = to_pointer(0x1925);
    (*sample2).stack[0] = to_pointer(0x1780);
    (*sample2).stack[1] = to_pointer(0x1760);
    (*sample2).frames_count = 2;
    {
        rt::temp!(t, SymbolizedSample);
        Symbolizer::symbolize_tick_sample(t.p(), symbolizer, sample2);
        SymbolizedSample::assign_move(symbolized, t.live());
    }
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        (*sample2).timestamp,
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        std::ptr::null_mut::<rt::c_void>(),
    );
    check_eq!(1, MockPlatform::posted_count(platform), c"1 == platform.posted_count()");
    rt::local!(sample3 = TickSample::construct());
    (*sample3).timestamp = TimeTicks::now();
    (*sample3).pc = to_pointer(0x1510);
    (*sample3).stack[0] = to_pointer(0x1780);
    (*sample3).stack[1] = to_pointer(0x1760);
    (*sample3).stack[2] = to_pointer(0x1740);
    (*sample3).frames_count = 3;
    {
        rt::temp!(t, SymbolizedSample);
        Symbolizer::symbolize_tick_sample(t.p(), symbolizer, sample3);
        SymbolizedSample::assign_move(symbolized, t.live());
    }
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        (*sample3).timestamp,
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        std::ptr::null_mut::<rt::c_void>(),
    );
    check_eq!(1, MockPlatform::posted_count(platform), c"1 == platform.posted_count()");
    // Teardown
    CpuProfilesCollection::stop_profiling(profiles, id);
    MockPlatform::clear_tasks(platform);
}

pub unsafe fn test_without_platform_max_samples_callback() {
    test_max_samples_callback(V8::get_current_platform() as *mut MockPlatform);
}

pub static REGISTER_TEST_MAX_SAMPLES_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_max_samples_callback() {
    CcTest::construct(
        REGISTER_TEST_MAX_SAMPLES_CALLBACK.p(),
        Some(test_without_platform_max_samples_callback),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"MaxSamplesCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure::to_fn(&Closure { _empty: 0 }),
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
    CpuProfilesCollection::set_cpu_profiler(profiles, profiler);
    let id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        CpuProfilesCollection::start_profiling(
            profiles,
            std::ptr::null::<i8>(),
            t.live(),
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        )
        .id
    };
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    rt::local!(symbolizer = Symbolizer::construct(instruction_stream_map));
    let entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    InstructionStreamMap::add_code(Symbolizer::instruction_stream_map(symbolizer), to_address(0x1500), entry1, 0x200);
    // We are building the following calls tree:
    // (root)#1 -> aaa #2 -> aaa #3 - sample1
    rt::local!(sample1 = TickSample::construct());
    (*sample1).pc = to_pointer(0x1600);
    (*sample1).stack[0] = to_pointer(0x1510);
    (*sample1).frames_count = 1;
    rt::object!(SymbolizedSample, symbolized = Symbolizer::symbolize_tick_sample(symbolizer, sample1));
    CpuProfilesCollection::add_path_to_current_profiles(
        profiles,
        TimeTicks::now(),
        &raw const (*symbolized).stack_trace,
        (*symbolized).src_pos,
        true,
        TimeDelta::new(),
        StateTag::JS,
        EmbedderStateTag::EMPTY,
        NULL_ADDRESS,
        NULL_ADDRESS,
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let profile = CpuProfilesCollection::stop_profiling(profiles, id);
    let mut node_id: u32 = 1;
    check_node_ids(ProfileTree::root(CpuProfile::top_down(profile)), &raw mut node_id);
    check_eq_2!(3, node_id.wrapping_sub(1), c"3u == nodeId - 1");
    check_eq!(1, CpuProfile::samples_count(profile), c"1 == profile->samples_count()");
}

pub static REGISTER_TEST_NO_SAMPLES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_samples() {
    CcTest::construct(
        REGISTER_TEST_NO_SAMPLES.p(),
        Some(test_no_samples),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"NoSamples".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_SAMPLES.p());
}

pub unsafe fn pick_child(parent: *const ProfileNode, name: *const i8) -> *const ProfileNode {
    let range = ProfileNode::children(parent);
    let mut begin = vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::begin(range);
    let end = vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::end(range);
    while !eq_wrap_iter_wrap_iter::<*mut ProfileNode>(begin, end) {
        let child = *begin.deref() as *const ProfileNode;
        if strcmp(CodeEntry::name(ProfileNode::entry(child)), name) == 0 {
            return child;
        }
        __wrap_iter::<*const *mut ProfileNode>::inc(&raw mut begin);
    }
    std::ptr::null::<ProfileNode>()
}

pub unsafe fn test_record_stack_trace_at_start_profiling() {
    // This test does not pass with inlining enabled since inlined functions
    // don't appear in the stack trace.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let p = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
    CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(unique_ptr<CpuProfiler, default_delete<CpuProfiler>>, iprofiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::with_p(p));
    ProfilerExtension::set_profiler_2(iprofiler.get());
    compile_run_str(
        c"function c() { startProfiling(); }\nfunction b() { c(); }\nfunction a() { b(); }\na();\nstopProfiling();"
            .as_ptr(),
    );
    check_eq!(1, CpuProfiler::get_profiles_count(iprofiler.arrow()), c"1 == iprofiler->GetProfilesCount()");
    let profile = CpuProfiler::get_profile(iprofiler.arrow(), 0);
    let top_down = CpuProfile::top_down(profile);
    let mut current = ProfileTree::root(top_down) as *const ProfileNode;
    ProfileNode::print(current, 0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     a
    //       b
    //         c
    // There can also be:
    //           startProfiling
    // if the sampler managed to get a tick.
    current = pick_child(current, rt::EMPTY.as_ptr());
    check_2!(current as *mut ProfileNode, c"const_cast<ProfileNode*>(current)");
    current = pick_child(current, c"a".as_ptr());
    check_2!(current as *mut ProfileNode, c"const_cast<ProfileNode*>(current)");
    current = pick_child(current, c"b".as_ptr());
    check_2!(current as *mut ProfileNode, c"const_cast<ProfileNode*>(current)");
    current = pick_child(current, c"c".as_ptr());
    check_2!(current as *mut ProfileNode, c"const_cast<ProfileNode*>(current)");
    check!(
        vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::empty(ProfileNode::children(current))
            || vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::size(ProfileNode::children(current)) == 1,
        c"current->children()->empty() || current->children()->size() == 1"
    );
    if vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::size(ProfileNode::children(current)) == 1 {
        current = pick_child(current, c"startProfiling".as_ptr());
        check!(
            vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::empty(ProfileNode::children(current)),
            c"current->children()->empty()"
        );
    }
}

pub static REGISTER_TEST_RECORD_STACK_TRACE_AT_START_PROFILING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_record_stack_trace_at_start_profiling() {
    CcTest::construct(
        REGISTER_TEST_RECORD_STACK_TRACE_AT_START_PROFILING.p(),
        Some(test_record_stack_trace_at_start_profiling),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"RecordStackTraceAtStartProfiling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    CpuProfilesCollection::set_cpu_profiler(collection, profiler);
    rt::local!(titles, array<array<i8, 16>, 100>);
    for i in 0..CpuProfilesCollection::MAX_SIMULTANEOUS_PROFILES {
        sn_print_f(
            <span<i8>>::from_array_mut::<array<i8, 16>, 16>(array::<array<i8, 16>, 100>::index_mut(titles, i as usize)),
            c"%d".as_ptr(),
            rt::va!(i),
        );
        let _cmp: bool = {
            rt::temp!(t, CpuProfilingOptions);
            cmp_eq_impl_cpu_profiling_status(
                CpuProfilingStatus::Started,
                CpuProfilesCollection::start_profiling(
                    collection,
                    array::<i8, 16>::data_mut(array::<array<i8, 16>, 100>::index_mut(titles, i as usize)),
                    {
                        CpuProfilingOptions::construct(
                            t.p(),
                            CpuProfilingMode::LeafNodeLineNumbers,
                            CpuProfilingOptions::NO_SAMPLE_LIMIT,
                            0,
                            MaybeLocal::<Context>::new(),
                            CpuProfileSource::Unspecified,
                        );
                        t.live()
                    },
                    unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                )
                .status,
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
        cmp_eq_impl_cpu_profiling_status(
            CpuProfilingStatus::ErrorTooManyProfilers,
            CpuProfilesCollection::start_profiling(
                collection,
                c"maximum".as_ptr(),
                {
                    CpuProfilingOptions::construct(
                        t.p(),
                        CpuProfilingMode::LeafNodeLineNumbers,
                        CpuProfilingOptions::NO_SAMPLE_LIMIT,
                        0,
                        MaybeLocal::<Context>::new(),
                        CpuProfileSource::Unspecified,
                    );
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            )
            .status,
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
    CcTest::construct(
        REGISTER_TEST_ISSUE51919.p(),
        Some(test_issue51919),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"Issue51919".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISSUE51919.p());
}

pub unsafe fn pick_child_cpu_profile_node(parent: *const CpuProfileNode, name: *const i8) -> *const CpuProfileNode {
    let mut i: i32 = 0;
    while i < CpuProfileNode::get_children_count(parent) {
        {
            let child = CpuProfileNode::get_child(parent, i);
            rt::object!(
                function_name = Utf8Value::construct(
                    CcTest::isolate(),
                    Local::<Value>::from_local(CpuProfileNode::get_function_name(child))
                )
            );
            if strcmp(Utf8Value::deref_mut(function_name), name) == 0 {
                return child;
            }
        }
        i += 1;
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn test_profile_node_script_id() {
    // This test does not pass with inlining enabled since inlined functions
    // don't appear in the stack trace.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let p = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
    CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(unique_ptr<CpuProfiler, default_delete<CpuProfiler>>, iprofiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::with_p(p));
    ProfilerExtension::set_profiler_2(iprofiler.get());
    let script_a = v8_compile(v8_str(c"function a() { startProfiling(); }\n".as_ptr()));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script_a), env));
    let script_b = v8_compile(v8_str(c"function b() { a(); }\nb();\nstopProfiling();\n".as_ptr()));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script_b), env));
    check_eq!(1, CpuProfiler::get_profiles_count(iprofiler.arrow()), c"1 == iprofiler->GetProfilesCount()");
    let profile = *LAST_PROFILE.p() as *const v8_profiler::CpuProfile;
    let mut current = v8_profiler::CpuProfile::get_top_down_root(profile);
    ProfileNode::print(current as *const ProfileNode, 0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     b
    //       a
    // There can also be:
    //         startProfiling
    // if the sampler managed to get a tick.
    current = pick_child_cpu_profile_node(current, rt::EMPTY.as_ptr());
    check_2!(current as *mut CpuProfileNode, c"const_cast<v8::CpuProfileNode*>(current)");
    current = pick_child_cpu_profile_node(current, c"b".as_ptr());
    check_2!(current as *mut CpuProfileNode, c"const_cast<v8::CpuProfileNode*>(current)");
    check_eq!(
        Script::script_id(Local::<Script>::arrow(&raw const script_b)),
        CpuProfileNode::get_script_id(current),
        c"script_b->ScriptId() == current->GetScriptId()"
    );
    current = pick_child_cpu_profile_node(current, c"a".as_ptr());
    check_2!(current as *mut CpuProfileNode, c"const_cast<v8::CpuProfileNode*>(current)");
    check_eq!(
        Script::script_id(Local::<Script>::arrow(&raw const script_a)),
        CpuProfileNode::get_script_id(current),
        c"script_a->ScriptId() == current->GetScriptId()"
    );
}

pub static REGISTER_TEST_PROFILE_NODE_SCRIPT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_node_script_id() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_NODE_SCRIPT_ID.p(),
        Some(test_profile_node_script_id),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeScriptId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_NODE_SCRIPT_ID.p());
}

pub static LINE_NUMBER_TEST_SOURCE_EXISTING_FUNCTIONS: rt::Global<*const i8> = rt::Global::new(
    c"function foo_at_the_first_line() {\n}\nfoo_at_the_first_line();\nfunction lazy_func_at_forth_line() {}\n"
        .as_ptr(),
);

pub static LINE_NUMBER_TEST_SOURCE_PROFILE_TIME_FUNCTIONS: rt::Global<*const i8> = rt::Global::new(c"// Empty first line\nfunction bar_at_the_second_line() {\n  foo_at_the_first_line();\n}\nbar_at_the_second_line();\nfunction lazy_func_at_6th_line() {}".as_ptr());

pub unsafe fn get_function_line_number(
    profiler: *mut CpuProfiler,
    env: *mut LocalContext,
    isolate: *mut isolate::Isolate,
    name: *const i8,
) -> i32 {
    let instruction_stream_map = Symbolizer::instruction_stream_map(CpuProfiler::symbolizer(profiler));
    let func = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(
            MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(name)),
            )),
        ))),
    );
    let func_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(JSFunction::abstract_code(func.arrow().arrow().arrow(), isolate).arrow()),
        std::ptr::null_mut::<usize>(),
    );
    if func_entry.is_null() {
        fatal!(c"%s".as_ptr(), name);
    }
    CodeEntry::line_and_column(func_entry).line
}

pub unsafe fn test_line_number() {
    CcTest::initialize_vm();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = CcTest::i_isolate();
    let _test_setup = rt::scoped(TestSetup::new());
    let _scope = rt::scoped(handles::HandleScope::new(isolate));
    compile_run_str(*LINE_NUMBER_TEST_SOURCE_EXISTING_FUNCTIONS.p());
    rt::object!(
        profiler =
            CpuProfiler::construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging)
    );
    {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfiler::start_profiling_str(
            profiler,
            c"LineNumber".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        );
    }
    compile_run_str(*LINE_NUMBER_TEST_SOURCE_PROFILE_TIME_FUNCTIONS.p());
    ProfilerEventsProcessor::stop_synchronously(CpuProfiler::processor(profiler));
    let is_lazy = V8_FLAGS.lazy.to_bool();
    check_eq!(
        1,
        get_function_line_number(profiler, env, isolate, c"foo_at_the_first_line".as_ptr()),
        c"1 == GetFunctionLineNumber(&profiler, &env, isolate, \"foo_at_the_first_line\")"
    );
    check_eq!(
        (if is_lazy { 0 } else { 4 }),
        get_function_line_number(profiler, env, isolate, c"lazy_func_at_forth_line".as_ptr()),
        c"is_lazy ? 0 : 4 == GetFunctionLineNumber(&profiler, &env, isolate, \"lazy_func_at_forth_line\")"
    );
    check_eq!(
        2,
        get_function_line_number(profiler, env, isolate, c"bar_at_the_second_line".as_ptr()),
        c"2 == GetFunctionLineNumber(&profiler, &env, isolate, \"bar_at_the_second_line\")"
    );
    check_eq!(
        (if is_lazy { 0 } else { 6 }),
        get_function_line_number(profiler, env, isolate, c"lazy_func_at_6th_line".as_ptr()),
        c"is_lazy ? 0 : 6 == GetFunctionLineNumber(&profiler, &env, isolate, \"lazy_func_at_6th_line\")"
    );
    CpuProfiler::stop_profiling(profiler, c"LineNumber".as_ptr());
}

pub static REGISTER_TEST_LINE_NUMBER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_line_number() {
    CcTest::construct(
        REGISTER_TEST_LINE_NUMBER.p(),
        Some(test_line_number),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"LineNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LINE_NUMBER.p());
}

pub unsafe fn test_bailout_reason() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbofan, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let p = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
    CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(unique_ptr<CpuProfiler, default_delete<CpuProfiler>>, iprofiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::with_p(p));
    ProfilerExtension::set_profiler_2(iprofiler.get());
    check_eq!(0, CpuProfiler::get_profiles_count(iprofiler.arrow()), c"0 == iprofiler->GetProfilesCount()");
    compile_run_str(c"function Debugger() {\n  startProfiling();\n}Debugger".as_ptr()).as_function();
    compile_run_str(c"%PrepareFunctionForOptimization(Debugger);%OptimizeFunctionOnNextCall(Debugger);%NeverOptimizeFunction(Debugger);Debugger();stopProfiling()".as_ptr());
    check_eq!(1, CpuProfiler::get_profiles_count(iprofiler.arrow()), c"1 == iprofiler->GetProfilesCount()");
    let profile = *LAST_PROFILE.p() as *const v8_profiler::CpuProfile;
    check_2!(profile, c"profile");
    let mut current = v8_profiler::CpuProfile::get_top_down_root(profile);
    ProfileNode::print(current as *const ProfileNode, 0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     kOptimizationDisabledForTest
    current = pick_child_cpu_profile_node(current, rt::EMPTY.as_ptr());
    check_2!(current as *mut CpuProfileNode, c"const_cast<v8::CpuProfileNode*>(current)");
    current = pick_child_cpu_profile_node(current, c"Debugger".as_ptr());
    check_2!(current as *mut CpuProfileNode, c"const_cast<v8::CpuProfileNode*>(current)");
    check!(
        strcmp(c"Optimization is always disabled".as_ptr(), CpuProfileNode::get_bailout_reason(current)) == 0,
        c"!strcmp(\"Optimization is always disabled\", current->GetBailoutReason())"
    );
}

pub static REGISTER_TEST_BAILOUT_REASON: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bailout_reason() {
    CcTest::construct(
        REGISTER_TEST_BAILOUT_REASON.p(),
        Some(test_bailout_reason),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"BailoutReason".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BAILOUT_REASON.p());
}

pub unsafe fn test_node_source_types() {
    rt::object!(tree = ProfileTree::construct(CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>()));
    rt::scoped!(
        CodeEntry,
        function_entry = CodeEntry::new(
            CodeTag::Function,
            c"function".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[&raw mut function_entry],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        builtin_entry = CodeEntry::new(
            CodeTag::Builtin,
            c"builtin".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[&raw mut builtin_entry],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        callback_entry = CodeEntry::new(
            CodeTag::Callback,
            c"callback".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[&raw mut callback_entry],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        regex_entry = CodeEntry::new(
            CodeTag::RegExp,
            c"regex".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[&raw mut regex_entry],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    rt::scoped!(
        CodeEntry,
        stub_entry = CodeEntry::new(
            CodeTag::Stub,
            c"stub".as_ptr(),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>()
            ),
            false,
            CodeEntryCodeType::JS
        )
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[&raw mut stub_entry],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[CodeEntry::gc_entry()],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[CodeEntry::idle_entry()],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[CodeEntry::program_entry()],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    ProfileTree::add_path_from_end(
        tree,
        &rt::scoped(vector::<*mut CodeEntry, allocator<*mut CodeEntry>>::from_initializer_list(initializer_list::of(
            &[CodeEntry::unresolved_entry()],
        )))
        .0,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        true,
    );
    let root = ProfileTree::root(tree);
    check_2!(root, c"root");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(root), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"root->source_type() == v8::CpuProfileNode::kInternal");
    let function_node = pick_child(root, c"function".as_ptr());
    check_2!(function_node, c"function_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(function_node), CpuProfileNodeSourceType::Script);
    rt::check!(_cmp, v8_fatal, c"function_node->source_type() == v8::CpuProfileNode::kScript");
    let builtin_node = pick_child(root, c"builtin".as_ptr());
    check_2!(builtin_node, c"builtin_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(builtin_node), CpuProfileNodeSourceType::Builtin);
    rt::check!(_cmp, v8_fatal, c"builtin_node->source_type() == v8::CpuProfileNode::kBuiltin");
    let callback_node = pick_child(root, c"callback".as_ptr());
    check_2!(callback_node, c"callback_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(callback_node), CpuProfileNodeSourceType::Callback);
    rt::check!(_cmp, v8_fatal, c"callback_node->source_type() == v8::CpuProfileNode::kCallback");
    let regex_node = pick_child(root, c"regex".as_ptr());
    check_2!(regex_node, c"regex_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(regex_node), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"regex_node->source_type() == v8::CpuProfileNode::kInternal");
    let stub_node = pick_child(root, c"stub".as_ptr());
    check_2!(stub_node, c"stub_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(stub_node), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"stub_node->source_type() == v8::CpuProfileNode::kInternal");
    let gc_node = pick_child(root, c"(garbage collector)".as_ptr());
    check_2!(gc_node, c"gc_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(gc_node), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"gc_node->source_type() == v8::CpuProfileNode::kInternal");
    let idle_node = pick_child(root, c"(idle)".as_ptr());
    check_2!(idle_node, c"idle_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(idle_node), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"idle_node->source_type() == v8::CpuProfileNode::kInternal");
    let program_node = pick_child(root, c"(program)".as_ptr());
    check_2!(program_node, c"program_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(program_node), CpuProfileNodeSourceType::Internal);
    rt::check!(_cmp, v8_fatal, c"program_node->source_type() == v8::CpuProfileNode::kInternal");
    let unresolved_node = pick_child(root, c"(unresolved function)".as_ptr());
    check_2!(unresolved_node, c"unresolved_node");
    let _cmp = cmp_eq_impl_source_type(ProfileNode::source_type(unresolved_node), CpuProfileNodeSourceType::Unresolved);
    rt::check!(_cmp, v8_fatal, c"unresolved_node->source_type() == v8::CpuProfileNode::kUnresolved");
}

pub static REGISTER_TEST_NODE_SOURCE_TYPES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_node_source_types() {
    CcTest::construct(
        REGISTER_TEST_NODE_SOURCE_TYPES.p(),
        Some(test_node_source_types),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"NodeSourceTypes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NODE_SOURCE_TYPES.p());
}

pub unsafe fn test_code_map_remove_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let entry = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1000), entry, 0x100);
    check!(
        InstructionStreamMap::remove_code(instruction_stream_map, entry),
        c"instruction_stream_map.RemoveCode(entry)"
    );
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1000), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1000))"
    );
    // Test that when two entries share the same address, we remove only the
    // entry that we desired to.
    let colliding_entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let colliding_entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1000), colliding_entry1, 0x100);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1000), colliding_entry2, 0x100);
    check!(
        InstructionStreamMap::remove_code(instruction_stream_map, colliding_entry1),
        c"instruction_stream_map.RemoveCode(colliding_entry1)"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1000), std::ptr::null_mut::<usize>()),
        colliding_entry2,
    );
    rt::check!(_cmp, v8_fatal, c"instruction_stream_map.FindEntry(ToAddress(0x1000)) == colliding_entry2");
    check!(
        InstructionStreamMap::remove_code(instruction_stream_map, colliding_entry2),
        c"instruction_stream_map.RemoveCode(colliding_entry2)"
    );
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1000), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1000))"
    );
}

pub static REGISTER_TEST_CODE_MAP_REMOVE_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_remove_code() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_REMOVE_CODE.p(),
        Some(test_code_map_remove_code),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapRemoveCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_REMOVE_CODE.p());
}

pub unsafe fn test_code_map_move_overlapping_code() {
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(instruction_stream_map = InstructionStreamMap::construct(storage));
    let colliding_entry1 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"aaa\0"));
    let colliding_entry2 = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"bbb\0"));
    let after_entry = CodeEntryStorage::create::<4>(CodeTag::Function, rt::literal(b"ccc\0"));
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1400), colliding_entry1, 0x200);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1400), colliding_entry2, 0x200);
    InstructionStreamMap::add_code(instruction_stream_map, to_address(0x1800), after_entry, 0x200);
    check_eq_3!(
        CodeEntry::instruction_start(colliding_entry1),
        to_address(0x1400),
        c"colliding_entry1->instruction_start() == ToAddress(0x1400)"
    );
    check_eq_3!(
        CodeEntry::instruction_start(colliding_entry2),
        to_address(0x1400),
        c"colliding_entry2->instruction_start() == ToAddress(0x1400)"
    );
    check_eq_3!(
        CodeEntry::instruction_start(after_entry),
        to_address(0x1800),
        c"after_entry->instruction_start() == ToAddress(0x1800)"
    );
    check_2!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1400), std::ptr::null_mut::<usize>()),
        c"instruction_stream_map.FindEntry(ToAddress(0x1400))"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1800), std::ptr::null_mut::<usize>()),
        after_entry,
    );
    rt::check!(_cmp, v8_fatal, c"instruction_stream_map.FindEntry(ToAddress(0x1800)) == after_entry");
    InstructionStreamMap::move_code(instruction_stream_map, to_address(0x1400), to_address(0x1600));
    check!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1400), std::ptr::null_mut::<usize>())
            .is_null(),
        c"!instruction_stream_map.FindEntry(ToAddress(0x1400))"
    );
    check_2!(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1600), std::ptr::null_mut::<usize>()),
        c"instruction_stream_map.FindEntry(ToAddress(0x1600))"
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(
        InstructionStreamMap::find_entry(instruction_stream_map, to_address(0x1800), std::ptr::null_mut::<usize>()),
        after_entry,
    );
    rt::check!(_cmp, v8_fatal, c"instruction_stream_map.FindEntry(ToAddress(0x1800)) == after_entry");
    check_eq_3!(
        CodeEntry::instruction_start(colliding_entry1),
        to_address(0x1600),
        c"colliding_entry1->instruction_start() == ToAddress(0x1600)"
    );
    check_eq_3!(
        CodeEntry::instruction_start(colliding_entry2),
        to_address(0x1600),
        c"colliding_entry2->instruction_start() == ToAddress(0x1600)"
    );
    check_eq_3!(
        CodeEntry::instruction_start(after_entry),
        to_address(0x1800),
        c"after_entry->instruction_start() == ToAddress(0x1800)"
    );
}

pub static REGISTER_TEST_CODE_MAP_MOVE_OVERLAPPING_CODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_move_overlapping_code() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_MOVE_OVERLAPPING_CODE.p(),
        Some(test_code_map_move_overlapping_code),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapMoveOverlappingCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_MOVE_OVERLAPPING_CODE.p());
}
