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
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_embedder_state_scope::embedder_state_tag;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Function, Local_Object, Local_ObjectTemplate, Local_Value, MaybeLocal_Context, MaybeLocal_Value,
    v8_Local_Script_c65f6,
};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, Task, TaskPriority, TaskRunner,
    ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_profiler::{
    CpuProfileNode, CpuProfilingOptions, CpuProfilingResult, DiscardedSamplesDelegate, cpu_profile_source,
    cpu_profiling_status, kCallerLineNumbers, kDebugNaming, kLazyLogging, kLeafNodeLineNumbers,
};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::JS;
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::span::span_i8;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::SNPrintF;
use crate::src::copies::base::logging::{CmpEQImpl_u32_u32, CmpGTImpl_u32_i32};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CpuProfiler, unique_ptr_DiscardedSamplesDelegate, unique_ptr_IdleTask,
    unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
    unique_ptr_SourcePositionTable,
};
use crate::src::copies::lib::__vector::vector::{
    ProfileStackTrace, vector_CodeEntry_ptr, vector_ProfileNode_ptr, vector_unique_ptr_Task,
};
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::init::v8::V8;
use crate::src::logging::code_events::log_event_listener_code_tag;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{Cast_JSFunction_JSReceiver_Handle, Cast_JSFunction_d281};
use crate::src::objects::js_function::JSFunction;
use crate::src::profiler::cpu_profiler::{CpuProfiler, ProfilerEventsProcessor};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryStorage, CodeEntry_kEmptyResourceName, CpuProfile, CpuProfilesCollection,
    InstructionStreamMap, LineAndColumn, ProfileNode, ProfileTree, code_entry_code_type,
};
use crate::src::profiler::symbolizer::{Symbolizer, Symbolizer_SymbolizedSample};
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::cctest::cctest::{
    CcTest, CcTestExtensionId, CompileRun, LocalContext, PROFILER_EXTENSION_ID, TestPlatform, v8_compile_Local_String_,
    v8_str,
};
use crate::test_::cctest::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_ProfileNode_ptr_ptr, op_eq___wrap_iter_const_ProfileNode_ptr_ptr_ref,
};
use crate::test_::cctest::copies::lib::__memory::shared_ptr::__Cr_shared_ptr_MockTaskRunner_cbfce;
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_MockPlatform_0_712_644a8, make_unique_68c4, unique_ptr_TestPlatform,
};
use crate::test_::cctest::copies::lib::array::{array_array_i8_16_100, array_i8_16};
use crate::test_::cctest::copies::lib::initializer_list::{
    initializer_list_CcTestExtensionId, initializer_list_CodeEntryAndPosition, initializer_list_CodeEntry_ptr,
};
use crate::test_::cctest::copies::src::base::logging::{
    CmpEQImpl_593a, CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr, CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr,
    CmpEQImpl_SourceType_SourceType, CmpEQImpl_mutrtcvoid_CodeEntry_ptr, CmpEQImpl_usize_optional_usize_ref,
    CmpNEImpl_CpuProfile_ptr_mutrtcvoid, CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr,
};
use crate::test_::cctest::profiler_extension::{ProfilerExtension, ProfilerExtension_last_profile};

pub unsafe fn TestProfileNodeFindOrAddChild() {
    CcTest::InitializeVM();
    let mut tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _tree = rt::guard(&raw mut tree);
    let node = ProfileTree::root(&raw const tree);
    let mut entry1 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry1 = rt::guard(&raw mut entry1);
    let childNode1 = ProfileNode::FindOrAddChild(
        node,
        &raw mut entry1,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!childNode1.is_null(), V8_Fatal, c"childNode1");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode1,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    let mut entry2 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry2 = rt::guard(&raw mut entry2);
    let childNode2 = ProfileNode::FindOrAddChild(
        node,
        &raw mut entry2,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!childNode2.is_null(), V8_Fatal, c"childNode2");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(childNode1, childNode2);
    rt::check!(_cmp, V8_Fatal, c"childNode1 != childNode2");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode1,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode2,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry2,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode2 == node->FindOrAddChild(&entry2, LineAndColumn{})");
    let mut entry3 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry3 = rt::guard(&raw mut entry3);
    let childNode3 = ProfileNode::FindOrAddChild(
        node,
        &raw mut entry3,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!childNode3.is_null(), V8_Fatal, c"childNode3");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(childNode1, childNode3);
    rt::check!(_cmp, V8_Fatal, c"childNode1 != childNode3");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(childNode2, childNode3);
    rt::check!(_cmp, V8_Fatal, c"childNode2 != childNode3");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode1,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode2,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry2,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode2 == node->FindOrAddChild(&entry2, LineAndColumn{})");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode3,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry3,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode3 == node->FindOrAddChild(&entry3, LineAndColumn{})");
}

pub static register_test_ProfileNodeFindOrAddChild: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileNodeFindOrAddChild() {
    CcTest::ctor(
        register_test_ProfileNodeFindOrAddChild.p(),
        Some(TestProfileNodeFindOrAddChild),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeFindOrAddChild".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileNodeFindOrAddChild.p());
}

pub unsafe fn TestProfileNodeFindOrAddChildWithLineNumber() {
    CcTest::InitializeVM();
    let mut tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _tree = rt::guard(&raw mut tree);
    let root = ProfileTree::root(&raw const tree);
    let mut a = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"a".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _a = rt::guard(&raw mut a);
    let a_node = ProfileNode::FindOrAddChild(
        root,
        &raw mut a,
        LineAndColumn { line: -1, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    let mut child1 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"child1".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _child1 = rt::guard(&raw mut child1);
    let child1_node = ProfileNode::FindOrAddChild(
        a_node,
        &raw mut child1,
        LineAndColumn { line: 22, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!child1_node.is_null(), V8_Fatal, c"child1_node");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        child1_node,
        ProfileNode::FindOrAddChild(
            a_node,
            &raw mut child1,
            LineAndColumn { line: 22, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"child1_node == a_node->FindOrAddChild(&child1, LineAndColumn{22})");
    let child2_node = ProfileNode::FindOrAddChild(
        a_node,
        &raw mut child1,
        LineAndColumn { line: 23, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!child2_node.is_null(), V8_Fatal, c"child2_node");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(child1_node, child2_node);
    rt::check!(_cmp, V8_Fatal, c"child1_node != child2_node");
}

pub static register_test_ProfileNodeFindOrAddChildWithLineNumber: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileNodeFindOrAddChildWithLineNumber() {
    CcTest::ctor(
        register_test_ProfileNodeFindOrAddChildWithLineNumber.p(),
        Some(TestProfileNodeFindOrAddChildWithLineNumber),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeFindOrAddChildWithLineNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileNodeFindOrAddChildWithLineNumber.p());
}

pub unsafe fn TestProfileNodeFindOrAddChildForSameFunction() {
    CcTest::InitializeVM();
    let aaa: *const i8 = c"aaa".as_ptr();
    let mut tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _tree = rt::guard(&raw mut tree);
    let node = ProfileTree::root(&raw const tree);
    let mut entry1 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        aaa,
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry1 = rt::guard(&raw mut entry1);
    let childNode1 = ProfileNode::FindOrAddChild(
        node,
        &raw mut entry1,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!childNode1.is_null(), V8_Fatal, c"childNode1");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode1,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry1,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode1 == node->FindOrAddChild(&entry1, LineAndColumn{})");
    // The same function again.
    let mut entry2 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        aaa,
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry2 = rt::guard(&raw mut entry2);
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode1,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry2,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode1 == node->FindOrAddChild(&entry2, LineAndColumn{})");
    // Now with a different security token.
    let mut entry3 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        aaa,
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry3 = rt::guard(&raw mut entry3);
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        childNode1,
        ProfileNode::FindOrAddChild(
            node,
            &raw mut entry3,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"childNode1 == node->FindOrAddChild(&entry3, LineAndColumn{})");
}

pub static register_test_ProfileNodeFindOrAddChildForSameFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileNodeFindOrAddChildForSameFunction() {
    CcTest::ctor(
        register_test_ProfileNodeFindOrAddChildForSameFunction.p(),
        Some(TestProfileNodeFindOrAddChildForSameFunction),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeFindOrAddChildForSameFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileNodeFindOrAddChildForSameFunction.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileTreeTestHelper {
    pub tree_: *const ProfileTree,
}

impl ProfileTreeTestHelper {
    #[inline]
    pub unsafe fn new(tree: *const ProfileTree) -> Self { Self { tree_: tree } }

    #[inline]
    pub unsafe fn Walk(
        this: *mut Self,
        entry1: *mut CodeEntry,
        entry2: *mut CodeEntry,
        entry3: *mut CodeEntry,
    ) -> *mut ProfileNode {
        let mut node = ProfileTree::root((*this).tree_);
        node = ProfileNode::FindChild(
            node,
            entry1,
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        );
        if node.is_null() {
            return std::ptr::null_mut::<ProfileNode>();
        }
        if !entry2.is_null() {
            node = ProfileNode::FindChild(
                node,
                entry2,
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            );
            if node.is_null() {
                return std::ptr::null_mut::<ProfileNode>();
            }
        }
        if !entry3.is_null() {
            node = ProfileNode::FindChild(
                node,
                entry3,
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            );
        }
        node
    }
}

pub unsafe fn TestProfileTreeAddPathFromEnd() {
    CcTest::InitializeVM();
    let mut entry1 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry1 = rt::guard(&raw mut entry1);
    let mut entry2 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry2 = rt::guard(&raw mut entry2);
    let mut entry3 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry3 = rt::guard(&raw mut entry3);
    let mut tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _tree = rt::guard(&raw mut tree);
    let mut helper = ProfileTreeTestHelper::new(&raw const tree);
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry2)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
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
    let mut path_vec = rt::room!(vector_CodeEntry_ptr);
    vector_CodeEntry_ptr::ctor_CodeEntry_ptr_ptr_0(
        &raw mut path_vec,
        &raw mut path as *mut *mut CodeEntry,
        (&raw mut path as *mut *mut CodeEntry).add(size_of::<[i8; 8]>()),
    );
    let _path_vec = rt::guard(&raw mut path_vec);
    ProfileTree::AddPathFromEnd(
        &raw mut tree,
        &raw const path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry2)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry3)"
    );
    let node1 = ProfileTreeTestHelper::Walk(
        &raw mut helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node1.is_null(), V8_Fatal, c"node1");
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"0u == node1->self_ticks()");
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry1)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry3)"
    );
    let node2 = ProfileTreeTestHelper::Walk(
        &raw mut helper,
        &raw mut entry1,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node2.is_null(), V8_Fatal, c"node2");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(node1, node2);
    rt::check!(_cmp, V8_Fatal, c"node1 != node2");
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(node2));
    rt::check!(_cmp, V8_Fatal, c"0u == node2->self_ticks()");
    rt::check!(
        ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry1).is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry2, &entry1)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry2).is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry2, &entry2)"
    );
    let node3 = ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry3);
    rt::check!(!node3.is_null(), V8_Fatal, c"node3");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(node1, node3);
    rt::check!(_cmp, V8_Fatal, c"node1 != node3");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(node2, node3);
    rt::check!(_cmp, V8_Fatal, c"node2 != node3");
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(node3));
    rt::check!(_cmp, V8_Fatal, c"1u == node3->self_ticks()");
    ProfileTree::AddPathFromEnd(
        &raw mut tree,
        &raw const path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        node1,
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"node1 == helper.Walk(&entry1)");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        node2,
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"node2 == helper.Walk(&entry1, &entry2)");
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        node3,
        ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry3),
    );
    rt::check!(_cmp, V8_Fatal, c"node3 == helper.Walk(&entry1, &entry2, &entry3)");
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"0u == node1->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(node2));
    rt::check!(_cmp, V8_Fatal, c"0u == node2->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(2, ProfileNode::self_ticks(node3));
    rt::check!(_cmp, V8_Fatal, c"2u == node3->self_ticks()");
    let mut path2: [*mut CodeEntry; 3] = [&raw mut entry2, &raw mut entry2, &raw mut entry1];
    let mut path2_vec = rt::room!(vector_CodeEntry_ptr);
    vector_CodeEntry_ptr::ctor_CodeEntry_ptr_ptr_0(
        &raw mut path2_vec,
        &raw mut path2 as *mut *mut CodeEntry,
        (&raw mut path2 as *mut *mut CodeEntry).add(size_of::<[i8; 3]>()),
    );
    let _path2_vec = rt::guard(&raw mut path2_vec);
    ProfileTree::AddPathFromEnd(
        &raw mut tree,
        &raw const path2_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry2)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry3)"
    );
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        node1,
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>(),
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"node1 == helper.Walk(&entry1)");
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry1,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry1)"
    );
    rt::check!(
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry3,
            std::ptr::null_mut::<CodeEntry>()
        )
        .is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry3)"
    );
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        node2,
        ProfileTreeTestHelper::Walk(
            &raw mut helper,
            &raw mut entry1,
            &raw mut entry2,
            std::ptr::null_mut::<CodeEntry>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"node2 == helper.Walk(&entry1, &entry2)");
    rt::check!(
        ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry1).is_null(),
        V8_Fatal,
        c"!helper.Walk(&entry1, &entry2, &entry1)"
    );
    let _cmp = CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(
        node3,
        ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry3),
    );
    rt::check!(_cmp, V8_Fatal, c"node3 == helper.Walk(&entry1, &entry2, &entry3)");
    let _cmp = CmpEQImpl_u32_u32(2, ProfileNode::self_ticks(node3));
    rt::check!(_cmp, V8_Fatal, c"2u == node3->self_ticks()");
    let node4 = ProfileTreeTestHelper::Walk(&raw mut helper, &raw mut entry1, &raw mut entry2, &raw mut entry2);
    rt::check!(!node4.is_null(), V8_Fatal, c"node4");
    let _cmp = CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(node3, node4);
    rt::check!(_cmp, V8_Fatal, c"node3 != node4");
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(node4));
    rt::check!(_cmp, V8_Fatal, c"1u == node4->self_ticks()");
}

pub static register_test_ProfileTreeAddPathFromEnd: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileTreeAddPathFromEnd() {
    CcTest::ctor(
        register_test_ProfileTreeAddPathFromEnd.p(),
        Some(TestProfileTreeAddPathFromEnd),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileTreeAddPathFromEnd".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileTreeAddPathFromEnd.p());
}

pub unsafe fn TestProfileTreeAddPathFromEndWithLineNumbers() {
    CcTest::InitializeVM();
    let mut a = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"a".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _a = rt::guard(&raw mut a);
    let mut b = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"b".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _b = rt::guard(&raw mut b);
    let mut c = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"c".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _c = rt::guard(&raw mut c);
    let mut tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _tree = rt::guard(&raw mut tree);
    let mut path = rt::room!(ProfileStackTrace);
    ProfileStackTrace::ctor_initializer_list_CodeEntryAndPosition(
        &raw mut path,
        initializer_list_CodeEntryAndPosition {
            __begin_: &[
                CodeEntryAndPosition {
                    code_entry: &raw mut c,
                    line_and_column: LineAndColumn { line: 5, column: CpuProfileNode::kNoColumnNumberInfo },
                },
                CodeEntryAndPosition {
                    code_entry: &raw mut b,
                    line_and_column: LineAndColumn { line: 3, column: CpuProfileNode::kNoColumnNumberInfo },
                },
                CodeEntryAndPosition {
                    code_entry: &raw mut a,
                    line_and_column: LineAndColumn { line: 1, column: CpuProfileNode::kNoColumnNumberInfo },
                },
            ] as *const [CodeEntryAndPosition; 3] as *const CodeEntryAndPosition,
            __size_: 3,
        },
    );
    let _path = rt::guard(&raw mut path);
    ProfileTree::AddPathFromEnd_ProfileStackTrace_ref(
        &raw mut tree,
        &raw const path,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
        kCallerLineNumbers,
    );
    let a_node = ProfileNode::FindChild(
        ProfileTree::root(&raw const tree),
        &raw mut a,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    ProfileTree::Print(&raw const tree);
    rt::check!(!a_node.is_null(), V8_Fatal, c"a_node");
    let b_node = ProfileNode::FindChild(
        a_node,
        &raw mut b,
        LineAndColumn { line: 1, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!b_node.is_null(), V8_Fatal, c"b_node");
    let c_node = ProfileNode::FindChild(
        b_node,
        &raw mut c,
        LineAndColumn { line: 3, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!c_node.is_null(), V8_Fatal, c"c_node");
}

pub static register_test_ProfileTreeAddPathFromEndWithLineNumbers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileTreeAddPathFromEndWithLineNumbers() {
    CcTest::ctor(
        register_test_ProfileTreeAddPathFromEndWithLineNumbers.p(),
        Some(TestProfileTreeAddPathFromEndWithLineNumbers),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileTreeAddPathFromEndWithLineNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileTreeAddPathFromEndWithLineNumbers.p());
}

pub unsafe fn TestProfileTreeCalculateTotalTicks() {
    CcTest::InitializeVM();
    let mut empty_tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut empty_tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _empty_tree = rt::guard(&raw mut empty_tree);
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(ProfileTree::root(&raw const empty_tree)));
    rt::check!(_cmp, V8_Fatal, c"0u == empty_tree.root()->self_ticks()");
    ProfileNode::IncrementSelfTicks(ProfileTree::root(&raw const empty_tree));
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(ProfileTree::root(&raw const empty_tree)));
    rt::check!(_cmp, V8_Fatal, c"1u == empty_tree.root()->self_ticks()");
    let mut entry1 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry1 = rt::guard(&raw mut entry1);
    let mut e1_path: [*mut CodeEntry; 1] = [&raw mut entry1];
    let mut e1_path_vec = rt::room!(vector_CodeEntry_ptr);
    vector_CodeEntry_ptr::ctor_CodeEntry_ptr_ptr_0(
        &raw mut e1_path_vec,
        &raw mut e1_path as *mut *mut CodeEntry,
        (&raw mut e1_path as *mut *mut CodeEntry).add(size_of::<[i8; 1]>()),
    );
    let _e1_path_vec = rt::guard(&raw mut e1_path_vec);
    let mut single_child_tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut single_child_tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _single_child_tree = rt::guard(&raw mut single_child_tree);
    ProfileTree::AddPathFromEnd(
        &raw mut single_child_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileNode::IncrementSelfTicks(ProfileTree::root(&raw const single_child_tree));
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(ProfileTree::root(&raw const single_child_tree)));
    rt::check!(_cmp, V8_Fatal, c"1u == single_child_tree.root()->self_ticks()");
    let mut single_child_helper = ProfileTreeTestHelper::new(&raw const single_child_tree);
    let mut node1 = ProfileTreeTestHelper::Walk(
        &raw mut single_child_helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node1.is_null(), V8_Fatal, c"node1");
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(ProfileTree::root(&raw const single_child_tree)));
    rt::check!(_cmp, V8_Fatal, c"1u == single_child_tree.root()->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"1u == node1->self_ticks()");
    let mut entry2 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry2 = rt::guard(&raw mut entry2);
    let mut e2_e1_path: [*mut CodeEntry; 2] = [&raw mut entry2, &raw mut entry1];
    let mut e2_e1_path_vec = rt::room!(vector_CodeEntry_ptr);
    vector_CodeEntry_ptr::ctor_CodeEntry_ptr_ptr_0(
        &raw mut e2_e1_path_vec,
        &raw mut e2_e1_path as *mut *mut CodeEntry,
        (&raw mut e2_e1_path as *mut *mut CodeEntry).add(size_of::<[i8; 2]>()),
    );
    let _e2_e1_path_vec = rt::guard(&raw mut e2_e1_path_vec);
    let mut flat_tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut flat_tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _flat_tree = rt::guard(&raw mut flat_tree);
    let mut flat_helper = ProfileTreeTestHelper::new(&raw const flat_tree);
    ProfileTree::AddPathFromEnd(
        &raw mut flat_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut flat_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut flat_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut flat_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut flat_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(ProfileTree::root(&raw const flat_tree)));
    rt::check!(_cmp, V8_Fatal, c"0u == flat_tree.root()->self_ticks()");
    node1 = ProfileTreeTestHelper::Walk(
        &raw mut flat_helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node1.is_null(), V8_Fatal, c"node1");
    let _cmp = CmpEQImpl_u32_u32(2, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"2u == node1->self_ticks()");
    let mut node2 = ProfileTreeTestHelper::Walk(
        &raw mut flat_helper,
        &raw mut entry1,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node2.is_null(), V8_Fatal, c"node2");
    let _cmp = CmpEQImpl_u32_u32(3, ProfileNode::self_ticks(node2));
    rt::check!(_cmp, V8_Fatal, c"3u == node2->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(ProfileTree::root(&raw const flat_tree)));
    rt::check!(_cmp, V8_Fatal, c"0u == flat_tree.root()->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(2, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"2u == node1->self_ticks()");
    let mut e2_path: [*mut CodeEntry; 1] = [&raw mut entry2];
    let mut e2_path_vec = rt::room!(vector_CodeEntry_ptr);
    vector_CodeEntry_ptr::ctor_CodeEntry_ptr_ptr_0(
        &raw mut e2_path_vec,
        &raw mut e2_path as *mut *mut CodeEntry,
        (&raw mut e2_path as *mut *mut CodeEntry).add(size_of::<[i8; 1]>()),
    );
    let _e2_path_vec = rt::guard(&raw mut e2_path_vec);
    let mut entry3 = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _entry3 = rt::guard(&raw mut entry3);
    let mut e3_path: [*mut CodeEntry; 1] = [&raw mut entry3];
    let mut e3_path_vec = rt::room!(vector_CodeEntry_ptr);
    vector_CodeEntry_ptr::ctor_CodeEntry_ptr_ptr_0(
        &raw mut e3_path_vec,
        &raw mut e3_path as *mut *mut CodeEntry,
        (&raw mut e3_path as *mut *mut CodeEntry).add(size_of::<[i8; 1]>()),
    );
    let _e3_path_vec = rt::guard(&raw mut e3_path_vec);
    let mut wide_tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut wide_tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _wide_tree = rt::guard(&raw mut wide_tree);
    let mut wide_helper = ProfileTreeTestHelper::new(&raw const wide_tree);
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e2_e1_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e2_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e2_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e2_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    ProfileTree::AddPathFromEnd(
        &raw mut wide_tree,
        &raw const e3_path_vec,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        true,
    );
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(ProfileTree::root(&raw const wide_tree)));
    rt::check!(_cmp, V8_Fatal, c"0u == wide_tree.root()->self_ticks()");
    node1 = ProfileTreeTestHelper::Walk(
        &raw mut wide_helper,
        &raw mut entry1,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node1.is_null(), V8_Fatal, c"node1");
    let _cmp = CmpEQImpl_u32_u32(2, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"2u == node1->self_ticks()");
    let node1_2 = ProfileTreeTestHelper::Walk(
        &raw mut wide_helper,
        &raw mut entry1,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node1_2.is_null(), V8_Fatal, c"node1_2");
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(node1_2));
    rt::check!(_cmp, V8_Fatal, c"1u == node1_2->self_ticks()");
    node2 = ProfileTreeTestHelper::Walk(
        &raw mut wide_helper,
        &raw mut entry2,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node2.is_null(), V8_Fatal, c"node2");
    let _cmp = CmpEQImpl_u32_u32(3, ProfileNode::self_ticks(node2));
    rt::check!(_cmp, V8_Fatal, c"3u == node2->self_ticks()");
    let node3 = ProfileTreeTestHelper::Walk(
        &raw mut wide_helper,
        &raw mut entry3,
        std::ptr::null_mut::<CodeEntry>(),
        std::ptr::null_mut::<CodeEntry>(),
    );
    rt::check!(!node3.is_null(), V8_Fatal, c"node3");
    let _cmp = CmpEQImpl_u32_u32(4, ProfileNode::self_ticks(node3));
    rt::check!(_cmp, V8_Fatal, c"4u == node3->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(0, ProfileNode::self_ticks(ProfileTree::root(&raw const wide_tree)));
    rt::check!(_cmp, V8_Fatal, c"0u == wide_tree.root()->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(2, ProfileNode::self_ticks(node1));
    rt::check!(_cmp, V8_Fatal, c"2u == node1->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(1, ProfileNode::self_ticks(node1_2));
    rt::check!(_cmp, V8_Fatal, c"1u == node1_2->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(3, ProfileNode::self_ticks(node2));
    rt::check!(_cmp, V8_Fatal, c"3u == node2->self_ticks()");
    let _cmp = CmpEQImpl_u32_u32(4, ProfileNode::self_ticks(node3));
    rt::check!(_cmp, V8_Fatal, c"4u == node3->self_ticks()");
}

pub static register_test_ProfileTreeCalculateTotalTicks: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileTreeCalculateTotalTicks() {
    CcTest::ctor(
        register_test_ProfileTreeCalculateTotalTicks.p(),
        Some(TestProfileTreeCalculateTotalTicks),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileTreeCalculateTotalTicks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileTreeCalculateTotalTicks.p());
}

#[inline]
pub unsafe fn ToAddress(n: i32) -> usize { n as usize }

#[inline]
pub unsafe fn ToPointer(n: i32) -> *mut rt::c_void { n as usize as *mut rt::c_void }

pub unsafe fn TestCodeMapAddCode() {
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr() as *const [i8; 4],
    );
    let entry3 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr() as *const [i8; 4],
    );
    let entry4 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"ddd".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1500), entry1, 0x200);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1700), entry2, 0x100);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1900), entry3, 0x50);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1950), entry4, 0x10);
    rt::check!(
        InstructionStreamMap::FindEntry(&raw mut instruction_stream_map, 0, std::ptr::null_mut::<usize>()).is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(0)"
    );
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500 - 1),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500 - 1))"
    );
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry1,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry1,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500 + 0x100),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500 + 0x100))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry1,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500 + 0x200 - 1),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500 + 0x200 - 1))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry2,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry2,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700 + 0x50),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x50))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry2,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700 + 0x100 - 1),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x100 - 1))");
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700 + 0x100),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1700 + 0x100))"
    );
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1900 - 1),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1900 - 1))"
    );
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry3,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1900),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry3 == instruction_stream_map.FindEntry(ToAddress(0x1900))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry3,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1900 + 0x28),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry3 == instruction_stream_map.FindEntry(ToAddress(0x1900 + 0x28))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry4,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1950),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry4,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1950 + 7),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x7))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry4,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1950 + 0x10 - 1),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry4 == instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x10 - 1))");
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1950 + 0x10),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1950 + 0x10))"
    );
    rt::check!(
        InstructionStreamMap::FindEntry(&raw mut instruction_stream_map, ToAddress(-1), std::ptr::null_mut::<usize>())
            .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0xFFFFFFFF))"
    );
}

pub static register_test_CodeMapAddCode: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapAddCode() {
    CcTest::ctor(
        register_test_CodeMapAddCode.p(),
        Some(TestCodeMapAddCode),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapAddCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CodeMapAddCode.p());
}

pub unsafe fn TestCodeMapMoveAndDeleteCode() {
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1500), entry1, 0x200);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1700), entry2, 0x100);
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry1,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1500))");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry2,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry2 == instruction_stream_map.FindEntry(ToAddress(0x1700))");
    InstructionStreamMap::MoveCode(&raw mut instruction_stream_map, ToAddress(0x1500), ToAddress(0x1700));
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        entry1,
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700),
            std::ptr::null_mut::<usize>(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"entry1 == instruction_stream_map.FindEntry(ToAddress(0x1700))");
}

pub static register_test_CodeMapMoveAndDeleteCode: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapMoveAndDeleteCode() {
    CcTest::ctor(
        register_test_CodeMapMoveAndDeleteCode.p(),
        Some(TestCodeMapMoveAndDeleteCode),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapMoveAndDeleteCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CodeMapMoveAndDeleteCode.p());
}

pub unsafe fn TestCodeMapClear() {
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1500), entry1, 0x200);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1700), entry2, 0x100);
    InstructionStreamMap::Clear(&raw mut instruction_stream_map);
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1500),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1500))"
    );
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1700),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1700))"
    );
    // Check that Clear() doesn't cause issues if called twice.
    InstructionStreamMap::Clear(&raw mut instruction_stream_map);
}

pub static register_test_CodeMapClear: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapClear() {
    CcTest::ctor(
        register_test_CodeMapClear.p(),
        Some(TestCodeMapClear),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapClear".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CodeMapClear.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSetup {
    pub old_flag_prof_browser_mode_: bool,
}

impl rt::Destroy for TestSetup {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSetup) { TestSetup::dtor(this) }
}

impl TestSetup {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { old_flag_prof_browser_mode_: (*v8_flags.p()).prof_browser_mode.to_bool() };
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).prof_browser_mode, false);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).prof_browser_mode, (*this).old_flag_prof_browser_mode_);
    }
}

pub unsafe fn TestSymbolizeTickSample() {
    let _test_setup = rt::scoped(TestSetup::new());
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let mut symbolizer = rt::room!(Symbolizer);
    Symbolizer::ctor(&raw mut symbolizer, &raw mut instruction_stream_map);
    let entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr() as *const [i8; 4],
    );
    let entry3 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1500),
        entry1,
        0x200,
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1700),
        entry2,
        0x100,
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1900),
        entry3,
        0x50,
    );
    // We are building the following calls tree:
    //      -> aaa         - sample1
    //  aaa -> bbb -> ccc  - sample2
    //      -> ccc -> aaa  - sample3
    rt::large!(sample1, TickSample);
    TickSample::ctor(sample1);
    (*sample1).pc = ToPointer(0x1600);
    (*sample1).tos = ToPointer(0x1500);
    (*sample1).stack[0] = ToPointer(0x1510);
    (*sample1).frames_count = 1;
    let mut symbolized = rt::room!(Symbolizer_SymbolizedSample);
    Symbolizer::SymbolizeTickSample(&raw mut symbolized, &raw mut symbolizer, sample1);
    let _symbolized = rt::guard(&raw mut symbolized);
    let stack_trace: *mut ProfileStackTrace = &raw mut symbolized.stack_trace;
    let _cmp = CmpEQImpl_i32_usize(2, ProfileStackTrace::size(stack_trace));
    rt::check!(_cmp, V8_Fatal, c"2 == stack_trace.size()");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry1, (*ProfileStackTrace::op_index(stack_trace, 0)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry1 == stack_trace[0].code_entry");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry1, (*ProfileStackTrace::op_index(stack_trace, 1)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry1 == stack_trace[1].code_entry");
    rt::large!(sample2, TickSample);
    TickSample::ctor(sample2);
    (*sample2).pc = ToPointer(0x1925);
    (*sample2).tos = ToPointer(0x1900);
    (*sample2).stack[0] = ToPointer(0x1780);
    (*sample2).stack[1] = ToPointer(0x10000);
    (*sample2).stack[2] = ToPointer(0x1620);
    (*sample2).frames_count = 3;
    {
        rt::temp!(t_1, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(t_1.p(), &raw mut symbolizer, sample2);
        Symbolizer_SymbolizedSample::op_assign(&raw mut symbolized, t_1.live())
    };
    ProfileStackTrace::__Cr_op_assign_ProfileStackTrace_ref_aa7a0(stack_trace, &raw const symbolized.stack_trace);
    let _cmp = CmpEQImpl_i32_usize(4, ProfileStackTrace::size(stack_trace));
    rt::check!(_cmp, V8_Fatal, c"4 == stack_trace.size()");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry3, (*ProfileStackTrace::op_index(stack_trace, 0)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry3 == stack_trace[0].code_entry");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry2, (*ProfileStackTrace::op_index(stack_trace, 1)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry2 == stack_trace[1].code_entry");
    let _cmp = CmpEQImpl_mutrtcvoid_CodeEntry_ptr(
        std::ptr::null_mut::<rt::c_void>(),
        (*ProfileStackTrace::op_index(stack_trace, 2)).code_entry,
    );
    rt::check!(_cmp, V8_Fatal, c"nullptr == stack_trace[2].code_entry");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry1, (*ProfileStackTrace::op_index(stack_trace, 3)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry1 == stack_trace[3].code_entry");
    rt::large!(sample3, TickSample);
    TickSample::ctor(sample3);
    (*sample3).pc = ToPointer(0x1510);
    (*sample3).tos = ToPointer(0x1500);
    (*sample3).stack[0] = ToPointer(0x1910);
    (*sample3).stack[1] = ToPointer(0x1610);
    (*sample3).frames_count = 2;
    {
        rt::temp!(t_2, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(t_2.p(), &raw mut symbolizer, sample3);
        Symbolizer_SymbolizedSample::op_assign(&raw mut symbolized, t_2.live())
    };
    ProfileStackTrace::__Cr_op_assign_ProfileStackTrace_ref_aa7a0(stack_trace, &raw const symbolized.stack_trace);
    let _cmp = CmpEQImpl_i32_usize(3, ProfileStackTrace::size(stack_trace));
    rt::check!(_cmp, V8_Fatal, c"3 == stack_trace.size()");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry1, (*ProfileStackTrace::op_index(stack_trace, 0)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry1 == stack_trace[0].code_entry");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry3, (*ProfileStackTrace::op_index(stack_trace, 1)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry3 == stack_trace[1].code_entry");
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(entry1, (*ProfileStackTrace::op_index(stack_trace, 2)).code_entry);
    rt::check!(_cmp, V8_Fatal, c"entry1 == stack_trace[2].code_entry");
}

pub static register_test_SymbolizeTickSample: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SymbolizeTickSample() {
    CcTest::ctor(
        register_test_SymbolizeTickSample.p(),
        Some(TestSymbolizeTickSample),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"SymbolizeTickSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SymbolizeTickSample.p());
}

pub unsafe fn CheckNodeIds(node: *const ProfileNode, expectedId: *mut u32) {
    let v_1 = *expectedId;
    *expectedId = v_1.wrapping_add(1);
    let _cmp = CmpEQImpl_u32_u32(v_1, ProfileNode::id(node));
    rt::check!(_cmp, V8_Fatal, c"(*expectedId)++ == node->id()");
    let range_1: *const vector_ProfileNode_ptr = ProfileNode::children(node);
    let mut begin_1 = vector_ProfileNode_ptr::begin(range_1);
    let end_1 = vector_ProfileNode_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_ProfileNode_ptr_ptr_ref(begin_1, end_1) {
        let child = *begin_1.op_deref() as *const ProfileNode;
        CheckNodeIds(child, expectedId);
        __wrap_iter_const_ProfileNode_ptr_ptr::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn TestSampleIds() {
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    let mut profiles = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut profiles, isolate);
    let _profiles = rt::guard(&raw mut profiles);
    CpuProfilesCollection::set_cpu_profiler(&raw mut profiles, profiler);
    let id: u32 = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            &raw mut profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal_Context::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let mut symbolizer = rt::room!(Symbolizer);
    Symbolizer::ctor(&raw mut symbolizer, &raw mut instruction_stream_map);
    let entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr() as *const [i8; 4],
    );
    let entry3 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1500),
        entry1,
        0x200,
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1700),
        entry2,
        0x100,
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1900),
        entry3,
        0x50,
    );
    // We are building the following calls tree:
    //                    -> aaa #3           - sample1
    // (root)#1 -> aaa #2 -> bbb #4 -> ccc #5 - sample2
    //                    -> ccc #6 -> aaa #7 - sample3
    rt::large!(sample1, TickSample);
    TickSample::ctor(sample1);
    (*sample1).timestamp = TimeTicks::Now();
    (*sample1).pc = ToPointer(0x1600);
    (*sample1).stack[0] = ToPointer(0x1510);
    (*sample1).frames_count = 1;
    let mut symbolized = rt::room!(Symbolizer_SymbolizedSample);
    Symbolizer::SymbolizeTickSample(&raw mut symbolized, &raw mut symbolizer, sample1);
    let _symbolized = rt::guard(&raw mut symbolized);
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        (*sample1).timestamp,
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::new_i32_0(1),
        std::ptr::null_mut::<rt::c_void>(),
    );
    rt::large!(sample2, TickSample);
    TickSample::ctor(sample2);
    (*sample2).timestamp = TimeTicks::Now();
    (*sample2).pc = ToPointer(0x1925);
    (*sample2).stack[0] = ToPointer(0x1780);
    (*sample2).stack[1] = ToPointer(0x10000);
    (*sample2).stack[2] = ToPointer(0x1620);
    (*sample2).frames_count = 3;
    {
        rt::temp!(t_2, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(t_2.p(), &raw mut symbolizer, sample2);
        Symbolizer_SymbolizedSample::op_assign(&raw mut symbolized, t_2.live())
    };
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        (*sample2).timestamp,
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::new_i32_0(2),
        std::ptr::null_mut::<rt::c_void>(),
    );
    rt::large!(sample3, TickSample);
    TickSample::ctor(sample3);
    (*sample3).timestamp = TimeTicks::Now();
    (*sample3).pc = ToPointer(0x1510);
    (*sample3).stack[0] = ToPointer(0x1910);
    (*sample3).stack[1] = ToPointer(0x1610);
    (*sample3).frames_count = 2;
    {
        rt::temp!(t_3, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(t_3.p(), &raw mut symbolizer, sample3);
        Symbolizer_SymbolizedSample::op_assign(&raw mut symbolized, t_3.live())
    };
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        (*sample3).timestamp,
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::new_i32_0(3),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let profile = CpuProfilesCollection::StopProfiling(&raw mut profiles, id);
    let mut nodeId: u32 = 1;
    CheckNodeIds(ProfileTree::root(CpuProfile::top_down(profile)), &raw mut nodeId);
    let _cmp = CmpEQImpl_u32_u32(7, nodeId.wrapping_sub(1));
    rt::check!(_cmp, V8_Fatal, c"7u == nodeId - 1");
    let _cmp = CmpEQImpl_i32_i32(3, CpuProfile::samples_count(profile));
    rt::check!(_cmp, V8_Fatal, c"3 == profile->samples_count()");
    let mut expected_id: [u32; 3] = [3, 5, 7];
    for i in 0..3i32 {
        let _cmp = CmpEQImpl_u32_u32(
            *(&raw mut expected_id as *mut u32).offset(i as isize),
            ProfileNode::id((*CpuProfile::sample(profile, i)).node),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_id[i] == profile->sample(i).node->id()");
        let _cmp = CmpEQImpl_usize_optional_usize_ref(
            *(TestSampleIds_expected_trace_id.p() as *const usize).offset(i as isize),
            &raw const (*CpuProfile::sample(profile, i)).trace_id,
        );
        rt::check!(_cmp, V8_Fatal, c"expected_trace_id[i] == profile->sample(i).trace_id");
    }
}

pub static register_test_SampleIds: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleIds() {
    CcTest::ctor(
        register_test_SampleIds.p(),
        Some(TestSampleIds),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"SampleIds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SampleIds.p());
}

pub static TestSampleIds_expected_trace_id: rt::Const<[usize; 3]> = rt::Const::new([1, 2, 3]);

pub unsafe fn TestSampleIds_StopProfilingByProfilerId() {
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    let mut profiles = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut profiles, isolate);
    let _profiles = rt::guard(&raw mut profiles);
    CpuProfilesCollection::set_cpu_profiler(&raw mut profiles, profiler);
    let result: CpuProfilingResult = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            &raw mut profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal_Context::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = CmpEQImpl_593a(result.status, cpu_profiling_status::kStarted);
    rt::check!(_cmp, V8_Fatal, c"result.status == CpuProfilingStatus::kStarted");
    let profile = CpuProfilesCollection::StopProfiling(&raw mut profiles, result.id);
    let _cmp = CmpNEImpl_CpuProfile_ptr_mutrtcvoid(profile, std::ptr::null_mut::<rt::c_void>());
    rt::check!(_cmp, V8_Fatal, c"profile != nullptr");
}

pub static register_test_SampleIds_StopProfilingByProfilerId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleIds_StopProfilingByProfilerId() {
    CcTest::ctor(
        register_test_SampleIds_StopProfilingByProfilerId.p(),
        Some(TestSampleIds_StopProfilingByProfilerId),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"SampleIds_StopProfilingByProfilerId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SampleIds_StopProfilingByProfilerId.p());
}

pub unsafe fn TestCpuProfilesCollectionDuplicateId() {
    let mut collection = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut collection, CcTest::i_isolate());
    let _collection = rt::guard(&raw mut collection);
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    CpuProfilesCollection::set_cpu_profiler(&raw mut collection, profiler);
    let profile_result: CpuProfilingResult = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_1.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal_Context::new(),
            cpu_profile_source::kUnspecified,
        );
        CpuProfilesCollection::StartProfiling(
            &raw mut collection,
            std::ptr::null::<i8>(),
            t_1.live(),
            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = CmpEQImpl_593a(cpu_profiling_status::kStarted, profile_result.status);
    rt::check!(_cmp, V8_Fatal, c"CpuProfilingStatus::kStarted == profile_result.status");
    let _cmp = CmpEQImpl_593a(
        cpu_profiling_status::kAlreadyStarted,
        CpuProfilesCollection::StartProfilingForTesting(&raw mut collection, profile_result.id).status,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"CpuProfilingStatus::kAlreadyStarted == collection.StartProfilingForTesting(profile_result.id).status"
    );
    CpuProfilesCollection::StopProfiling(&raw mut collection, profile_result.id);
}

pub static register_test_CpuProfilesCollectionDuplicateId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CpuProfilesCollectionDuplicateId() {
    CcTest::ctor(
        register_test_CpuProfilesCollectionDuplicateId.p(),
        Some(TestCpuProfilesCollectionDuplicateId),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CpuProfilesCollectionDuplicateId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CpuProfilesCollectionDuplicateId.p());
}

pub unsafe fn TestCpuProfilesCollectionDuplicateTitle() {
    let mut collection = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut collection, CcTest::i_isolate());
    let _collection = rt::guard(&raw mut collection);
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    CpuProfilesCollection::set_cpu_profiler(&raw mut collection, profiler);
    let profile_result: CpuProfilingResult = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            &raw mut collection,
            c"duplicate".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal_Context::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = CmpEQImpl_593a(cpu_profiling_status::kStarted, profile_result.status);
    rt::check!(_cmp, V8_Fatal, c"CpuProfilingStatus::kStarted == profile_result.status");
    let _cmp: bool = {
        rt::temp!(t_2, CpuProfilingOptions);
        CmpEQImpl_593a(
            cpu_profiling_status::kAlreadyStarted,
            CpuProfilesCollection::StartProfiling(
                &raw mut collection,
                c"duplicate".as_ptr(),
                {
                    CpuProfilingOptions::ctor_CpuProfilingMode(
                        t_2.p(),
                        kLeafNodeLineNumbers,
                        CpuProfilingOptions::kNoSampleLimit,
                        0,
                        MaybeLocal_Context::new(),
                        cpu_profile_source::kUnspecified,
                    );
                    t_2.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
            )
            .status,
        )
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"CpuProfilingStatus::kAlreadyStarted == collection.StartProfiling(\"duplicate\").status"
    );
    CpuProfilesCollection::StopProfiling(&raw mut collection, profile_result.id);
}

pub static register_test_CpuProfilesCollectionDuplicateTitle: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CpuProfilesCollectionDuplicateTitle() {
    CcTest::ctor(
        register_test_CpuProfilesCollectionDuplicateTitle.p(),
        Some(TestCpuProfilesCollectionDuplicateTitle),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CpuProfilesCollectionDuplicateTitle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CpuProfilesCollectionDuplicateTitle.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateImpl {
    pub base: DiscardedSamplesDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateImpl_vtable {
    pub destroy: unsafe fn(*mut DiscardedSamplesDelegateImpl),
    pub delete: unsafe fn(*mut DiscardedSamplesDelegateImpl),
    pub Notify: unsafe fn(*mut DiscardedSamplesDelegateImpl),
}

impl rt::Destroy for DiscardedSamplesDelegateImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiscardedSamplesDelegateImpl) { DiscardedSamplesDelegateImpl::dtor(this) }
}

pub static DiscardedSamplesDelegateImpl_VTABLE: rt::Const<(rt::VTable<DiscardedSamplesDelegateImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardedSamplesDelegateImpl_vtable {
            destroy: DiscardedSamplesDelegateImpl::dtor,
            delete: |p0| unsafe {
                DiscardedSamplesDelegateImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Notify: DiscardedSamplesDelegateImpl::Notify,
        },
    },));

impl DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn new_DiscardedSamplesDelegateImpl_ref(p1: *mut Self) -> Self {
        let mut this = Self { base: DiscardedSamplesDelegate::new_DiscardedSamplesDelegate_ref(&raw const (*p1).base) };
        this.base.vptr = &raw const DiscardedSamplesDelegateImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DiscardedSamplesDelegate::dtor(this as *mut DiscardedSamplesDelegate); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DiscardedSamplesDelegate::new() };
        this.base.vptr = &raw const DiscardedSamplesDelegateImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Notify(this: *mut Self) {
        let _cmp = CmpGTImpl_u32_i32(DiscardedSamplesDelegate::GetId(this as *const DiscardedSamplesDelegate), 0);
        rt::check!(_cmp, V8_Fatal, c"GetId() > 0");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: TestPlatform,
    pub mock_task_runner_: __Cr_shared_ptr_MockTaskRunner_cbfce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MockPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MockPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MockPlatform) -> i32,
    pub GetForegroundTaskRunner: unsafe fn(*mut MockPlatform, *mut Isolate, TaskPriority) -> shared_ptr_TaskRunner,
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MockPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MockPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MockPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MockPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MockPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static MockPlatform_VTABLE: rt::Const<(rt::VTable<MockPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatform_vtable {
        destroy: MockPlatform::dtor,
        delete: |p0| unsafe {
            MockPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: |p0| unsafe { TestPlatform::GetPageAllocator(p0 as *mut TestPlatform) },
        GetThreadIsolatedAllocator: |p0| unsafe { TestPlatform::GetThreadIsolatedAllocator(p0 as *mut TestPlatform) },
        GetZeroSegmentSize: |p0| unsafe { Platform::GetZeroSegmentSize(p0 as *mut Platform) },
        OnCriticalMemoryPressure: |p0| unsafe { TestPlatform::OnCriticalMemoryPressure(p0 as *mut TestPlatform) },
        NumberOfWorkerThreads: |p0| unsafe { TestPlatform::NumberOfWorkerThreads(p0 as *mut TestPlatform) },
        GetForegroundTaskRunner: MockPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: |p0, p1| unsafe { TestPlatform::IdleTasksEnabled(p0 as *mut TestPlatform, p1) },
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: |p0| unsafe { TestPlatform::MonotonicallyIncreasingTime(p0 as *mut TestPlatform) },
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: |p0| unsafe { TestPlatform::CurrentClockTimeMillis(p0 as *mut TestPlatform) },
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
        GetTracingController: |p0| unsafe { TestPlatform::GetTracingController(p0 as *mut TestPlatform) },
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe {
            TestPlatform::CreateJobImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3)
        },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            TestPlatform::PostTaskOnWorkerThreadImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            TestPlatform::PostDelayedTaskOnWorkerThreadImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3, p4)
        },
    },
},));

impl MockPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_shared_ptr_MockTaskRunner_cbfce::dtor(&raw mut (*this).mock_task_runner_);
        TestPlatform::dtor(this as *mut TestPlatform);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestPlatform::new(),
            mock_task_runner_: __Cr_shared_ptr_MockTaskRunner_cbfce::new_MockTaskRunner_0(rt::new_at(
                rt::operator_new(size_of::<MockPlatform_MockTaskRunner>()) as *mut MockPlatform_MockTaskRunner,
                MockPlatform_MockTaskRunner::new(),
            )),
        };
        this.base.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        p1: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr_TaskRunner {
        shared_ptr_TaskRunner::__Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_144d8(
            (*this).mock_task_runner_,
        )
    }

    #[inline]
    pub unsafe fn posted_count(this: *mut Self) -> i32 {
        MockPlatform_MockTaskRunner::posted_count((*this).mock_task_runner_.op_arrow())
    }

    #[inline]
    pub unsafe fn ClearTasks(this: *mut Self) {
        MockPlatform_MockTaskRunner::ClearTasks((*this).mock_task_runner_.op_arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform_MockTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const MockPlatform_MockTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const MockPlatform_MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockPlatform_MockTaskRunner),
    pub delete: unsafe fn(*mut MockPlatform_MockTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut MockPlatform_MockTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockTaskRunner {
    pub base: TaskRunner,
    pub posted_count_: i32,
    pub delay_: f64,
    pub task_: __Cr_unique_ptr_Task_abff1,
    pub tasks_: vector_unique_ptr_Task,
}

pub static MockPlatform_MockTaskRunner_VTABLE: rt::Const<(rt::VTable<MockPlatform_MockTaskRunner_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockPlatform_MockTaskRunner_vtable {
            IdleTasksEnabled: MockPlatform_MockTaskRunner::IdleTasksEnabled,
            NonNestableTasksEnabled: MockPlatform_MockTaskRunner::NonNestableTasksEnabled,
            NonNestableDelayedTasksEnabled: MockPlatform_MockTaskRunner::NonNestableDelayedTasksEnabled,
            destroy: MockPlatform_MockTaskRunner::dtor,
            delete: |p0| unsafe {
                MockPlatform_MockTaskRunner::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PostTaskImpl: |p0, p1, p2| unsafe { MockPlatform_MockTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2) },
            PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
                TaskRunner::PostNonNestableTaskImpl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2)
            },
            PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                MockPlatform_MockTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
            },
            PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                TaskRunner::PostNonNestableDelayedTaskImpl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
            },
            PostIdleTaskImpl: |p0, p1, p2| unsafe {
                MockPlatform_MockTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

impl MockPlatform_MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TaskRunner::new(),
            posted_count_: 0,
            delay_: -1.0,
            task_: __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0(),
            tasks_: vector_unique_ptr_Task::new(),
        };
        this.base.vptr = &raw const MockPlatform_MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockPlatform_MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        vector_unique_ptr_Task::dtor(&raw mut (*this).tasks_);
        __Cr_unique_ptr_Task_abff1::dtor(&raw mut (*this).task_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, p2: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        vector_unique_ptr_Task::push_back(&raw mut (*this).tasks_, &raw mut task);
        (*this).posted_count_ = (*this).posted_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        p3: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_Task_abff1::op_assign(&raw mut (*this).task_, &raw mut task);
        (*this).delay_ = delay_in_seconds;
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, p2: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { false }

    // The runner supports non-nestable tasks (as that's required by cctests)
    // but they are never executed.
    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn posted_count(this: *mut Self) -> i32 { (*this).posted_count_ }

    #[inline]
    pub unsafe fn ClearTasks(this: *mut Self) {
        vector_unique_ptr_Task::clear(&raw mut (*this).tasks_);
        __Cr_unique_ptr_Task_abff1::reset(&raw mut (*this).task_, std::ptr::null_mut::<Task>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda {
    pub _empty: u8,
}

impl Lambda {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::new_MockPlatform_4e03(&mut rt::scoped(__Cr_make_unique_MockPlatform_0_712_644a8()).0)
    }
}

pub unsafe fn TestMaxSamplesCallback(platform: *mut MockPlatform) {
    let isolate = CcTest::i_isolate();
    let mut profiles = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut profiles, isolate);
    let _profiles = rt::guard(&raw mut profiles);
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    CpuProfilesCollection::set_cpu_profiler(&raw mut profiles, profiler);
    let mut impl_ = make_unique_68c4(&mut rt::scoped(DiscardedSamplesDelegateImpl::new()).0);
    let _impl = rt::guard(&raw mut impl_);
    let id: u32 = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            &raw mut profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    1,
                    1,
                    MaybeLocal_Context::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_e335(&raw mut impl_),
        )
        .id
    };
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let mut symbolizer = rt::room!(Symbolizer);
    Symbolizer::ctor(&raw mut symbolizer, &raw mut instruction_stream_map);
    rt::large!(sample1, TickSample);
    TickSample::ctor(sample1);
    (*sample1).timestamp = TimeTicks::Now();
    (*sample1).pc = ToPointer(0x1600);
    (*sample1).stack[0] = ToPointer(0x1510);
    (*sample1).frames_count = 1;
    let mut symbolized = rt::room!(Symbolizer_SymbolizedSample);
    Symbolizer::SymbolizeTickSample(&raw mut symbolized, &raw mut symbolizer, sample1);
    let _symbolized = rt::guard(&raw mut symbolized);
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        (*sample1).timestamp,
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _cmp = CmpEQImpl_i32_i32(0, MockPlatform::posted_count(platform));
    rt::check!(_cmp, V8_Fatal, c"0 == platform.posted_count()");
    rt::large!(sample2, TickSample);
    TickSample::ctor(sample2);
    (*sample2).timestamp = TimeTicks::Now();
    (*sample2).pc = ToPointer(0x1925);
    (*sample2).stack[0] = ToPointer(0x1780);
    (*sample2).stack[1] = ToPointer(0x1760);
    (*sample2).frames_count = 2;
    {
        rt::temp!(t_2, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(t_2.p(), &raw mut symbolizer, sample2);
        Symbolizer_SymbolizedSample::op_assign(&raw mut symbolized, t_2.live())
    };
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        (*sample2).timestamp,
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _cmp = CmpEQImpl_i32_i32(1, MockPlatform::posted_count(platform));
    rt::check!(_cmp, V8_Fatal, c"1 == platform.posted_count()");
    rt::large!(sample3, TickSample);
    TickSample::ctor(sample3);
    (*sample3).timestamp = TimeTicks::Now();
    (*sample3).pc = ToPointer(0x1510);
    (*sample3).stack[0] = ToPointer(0x1780);
    (*sample3).stack[1] = ToPointer(0x1760);
    (*sample3).stack[2] = ToPointer(0x1740);
    (*sample3).frames_count = 3;
    {
        rt::temp!(t_3, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(t_3.p(), &raw mut symbolizer, sample3);
        Symbolizer_SymbolizedSample::op_assign(&raw mut symbolized, t_3.live())
    };
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        (*sample3).timestamp,
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _cmp = CmpEQImpl_i32_i32(1, MockPlatform::posted_count(platform));
    rt::check!(_cmp, V8_Fatal, c"1 == platform.posted_count()");
    // Teardown
    CpuProfilesCollection::StopProfiling(&raw mut profiles, id);
    MockPlatform::ClearTasks(platform);
}

pub unsafe fn TestWithoutPlatformMaxSamplesCallback() {
    TestMaxSamplesCallback(V8::GetCurrentPlatform() as *mut MockPlatform);
}

pub static register_test_MaxSamplesCallback: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MaxSamplesCallback() {
    CcTest::ctor(
        register_test_MaxSamplesCallback.p(),
        Some(TestWithoutPlatformMaxSamplesCallback),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"MaxSamplesCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda::to_fn(&Lambda { _empty: 0 }),
    );
    rt::at_exit(register_test_MaxSamplesCallback.p());
}

pub unsafe fn TestNoSamples() {
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    let mut profiles = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut profiles, isolate);
    let _profiles = rt::guard(&raw mut profiles);
    CpuProfilesCollection::set_cpu_profiler(&raw mut profiles, profiler);
    let id: u32 = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_1.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal_Context::new(),
            cpu_profile_source::kUnspecified,
        );
        CpuProfilesCollection::StartProfiling(
            &raw mut profiles,
            std::ptr::null::<i8>(),
            t_1.live(),
            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let mut symbolizer = rt::room!(Symbolizer);
    Symbolizer::ctor(&raw mut symbolizer, &raw mut instruction_stream_map);
    let entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(
        Symbolizer::instruction_stream_map(&raw mut symbolizer),
        ToAddress(0x1500),
        entry1,
        0x200,
    );
    // We are building the following calls tree:
    // (root)#1 -> aaa #2 -> aaa #3 - sample1
    rt::large!(sample1, TickSample);
    TickSample::ctor(sample1);
    (*sample1).pc = ToPointer(0x1600);
    (*sample1).stack[0] = ToPointer(0x1510);
    (*sample1).frames_count = 1;
    let mut symbolized = rt::room!(Symbolizer_SymbolizedSample);
    Symbolizer::SymbolizeTickSample(&raw mut symbolized, &raw mut symbolizer, sample1);
    let _symbolized = rt::guard(&raw mut symbolized);
    CpuProfilesCollection::AddPathToCurrentProfiles(
        &raw mut profiles,
        TimeTicks::Now(),
        &raw const symbolized.stack_trace,
        symbolized.src_pos,
        true,
        TimeDelta::new(),
        JS,
        embedder_state_tag::EMPTY,
        kNullAddress,
        kNullAddress,
        optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let profile = CpuProfilesCollection::StopProfiling(&raw mut profiles, id);
    let mut nodeId: u32 = 1;
    CheckNodeIds(ProfileTree::root(CpuProfile::top_down(profile)), &raw mut nodeId);
    let _cmp = CmpEQImpl_u32_u32(3, nodeId.wrapping_sub(1));
    rt::check!(_cmp, V8_Fatal, c"3u == nodeId - 1");
    let _cmp = CmpEQImpl_i32_i32(1, CpuProfile::samples_count(profile));
    rt::check!(_cmp, V8_Fatal, c"1 == profile->samples_count()");
}

pub static register_test_NoSamples: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NoSamples() {
    CcTest::ctor(
        register_test_NoSamples.p(),
        Some(TestNoSamples),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"NoSamples".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NoSamples.p());
}

pub unsafe fn PickChild(parent: *const ProfileNode, name: *const i8) -> *const ProfileNode {
    let range_1: *const vector_ProfileNode_ptr = ProfileNode::children(parent);
    let mut begin_1 = vector_ProfileNode_ptr::begin(range_1);
    let end_1 = vector_ProfileNode_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_ProfileNode_ptr_ptr_ref(begin_1, end_1) {
        let child = *begin_1.op_deref() as *const ProfileNode;
        if strcmp(CodeEntry::name(ProfileNode::entry(child)), name) == 0 {
            return child;
        }
        __wrap_iter_const_ProfileNode_ptr_ptr::op_inc(&raw mut begin_1);
    }
    std::ptr::null::<ProfileNode>()
}

pub unsafe fn TestRecordStackTraceAtStartProfiling() {
    // This test does not pass with inlining enabled since inlined functions
    // don't appear in the stack trace.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, false);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list_CcTestExtensionId {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    let mut context_scope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut context_scope, env);
    let _context_scope = rt::guard(&raw mut context_scope);
    let p_1 = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
    CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut iprofiler = unique_ptr_CpuProfiler::new_default_delete_CpuProfiler_0_CpuProfiler_ptr(p_1);
    let _iprofiler = rt::guard(&raw mut iprofiler);
    ProfilerExtension::internal_set_profiler_CpuProfiler_ptr_9acef(iprofiler.get());
    CompileRun(
        c"function c() { startProfiling(); }\nfunction b() { c(); }\nfunction a() { b(); }\na();\nstopProfiling();"
            .as_ptr(),
    );
    let _cmp = CmpEQImpl_i32_i32(1, CpuProfiler::GetProfilesCount(iprofiler.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    let profile = CpuProfiler::GetProfile(iprofiler.op_arrow(), 0);
    let topDown = CpuProfile::top_down(profile);
    let mut current = ProfileTree::root(topDown) as *const ProfileNode;
    ProfileNode::Print(current, 0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     a
    //       b
    //         c
    // There can also be:
    //           startProfiling
    // if the sampler managed to get a tick.
    current = PickChild(current, rt::EMPTY.as_ptr());
    rt::check!(!(current as *mut ProfileNode).is_null(), V8_Fatal, c"const_cast<ProfileNode*>(current)");
    current = PickChild(current, c"a".as_ptr());
    rt::check!(!(current as *mut ProfileNode).is_null(), V8_Fatal, c"const_cast<ProfileNode*>(current)");
    current = PickChild(current, c"b".as_ptr());
    rt::check!(!(current as *mut ProfileNode).is_null(), V8_Fatal, c"const_cast<ProfileNode*>(current)");
    current = PickChild(current, c"c".as_ptr());
    rt::check!(!(current as *mut ProfileNode).is_null(), V8_Fatal, c"const_cast<ProfileNode*>(current)");
    rt::check!(
        vector_ProfileNode_ptr::empty(ProfileNode::children(current))
            || vector_ProfileNode_ptr::size(ProfileNode::children(current)) == 1,
        V8_Fatal,
        c"current->children()->empty() || current->children()->size() == 1"
    );
    if vector_ProfileNode_ptr::size(ProfileNode::children(current)) == 1 {
        current = PickChild(current, c"startProfiling".as_ptr());
        rt::check!(
            vector_ProfileNode_ptr::empty(ProfileNode::children(current)),
            V8_Fatal,
            c"current->children()->empty()"
        );
    }
}

pub static register_test_RecordStackTraceAtStartProfiling: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RecordStackTraceAtStartProfiling() {
    CcTest::ctor(
        register_test_RecordStackTraceAtStartProfiling.p(),
        Some(TestRecordStackTraceAtStartProfiling),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"RecordStackTraceAtStartProfiling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_RecordStackTraceAtStartProfiling.p());
}

pub unsafe fn TestIssue51919() {
    let mut collection = rt::room!(CpuProfilesCollection);
    CpuProfilesCollection::ctor(&raw mut collection, CcTest::i_isolate());
    let _collection = rt::guard(&raw mut collection);
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    CpuProfilesCollection::set_cpu_profiler(&raw mut collection, profiler);
    rt::large!(titles, array_array_i8_16_100);
    for i in 0..CpuProfilesCollection::kMaxSimultaneousProfiles {
        SNPrintF(span_i8::new_i8_16(array_array_i8_16_100::op_index(titles, i as usize)), c"%d".as_ptr(), rt::va!(i));
        let _cmp: bool = {
            rt::temp!(t_1, CpuProfilingOptions);
            CmpEQImpl_593a(
                cpu_profiling_status::kStarted,
                CpuProfilesCollection::StartProfiling(
                    &raw mut collection,
                    array_i8_16::data(array_array_i8_16_100::op_index(titles, i as usize)),
                    {
                        CpuProfilingOptions::ctor_CpuProfilingMode(
                            t_1.p(),
                            kLeafNodeLineNumbers,
                            CpuProfilingOptions::kNoSampleLimit,
                            0,
                            MaybeLocal_Context::new(),
                            cpu_profile_source::kUnspecified,
                        );
                        t_1.live()
                    },
                    unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
                )
                .status,
            )
        };
        rt::check!(
            _cmp,
            V8_Fatal,
            c"CpuProfilingStatus::kStarted == collection.StartProfiling(titles[i].data()).status"
        );
    }
    let _cmp: bool = {
        rt::temp!(t_2, CpuProfilingOptions);
        CmpEQImpl_593a(
            cpu_profiling_status::kErrorTooManyProfilers,
            CpuProfilesCollection::StartProfiling(
                &raw mut collection,
                c"maximum".as_ptr(),
                {
                    CpuProfilingOptions::ctor_CpuProfilingMode(
                        t_2.p(),
                        kLeafNodeLineNumbers,
                        CpuProfilingOptions::kNoSampleLimit,
                        0,
                        MaybeLocal_Context::new(),
                        cpu_profile_source::kUnspecified,
                    );
                    t_2.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
            )
            .status,
        )
    };
    rt::check!(
        _cmp,
        V8_Fatal,
        c"CpuProfilingStatus::kErrorTooManyProfilers == collection.StartProfiling(\"maximum\").status"
    );
}

pub static register_test_Issue51919: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Issue51919() {
    CcTest::ctor(
        register_test_Issue51919.p(),
        Some(TestIssue51919),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"Issue51919".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_Issue51919.p());
}

pub unsafe fn PickChild_CpuProfileNode_ptr(parent: *const CpuProfileNode, name: *const i8) -> *const CpuProfileNode {
    let mut i: i32 = 0;
    while i < CpuProfileNode::GetChildrenCount(parent) {
        {
            let child = CpuProfileNode::GetChild(parent, i);
            let mut function_name = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut function_name,
                CcTest::isolate(),
                Local_Value::new_String_(CpuProfileNode::GetFunctionName(child)),
            );
            let _function_name = rt::guard(&raw mut function_name);
            if strcmp(String__Utf8Value::op_deref(&raw mut function_name), name) == 0 {
                return child;
            }
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn TestProfileNodeScriptId() {
    // This test does not pass with inlining enabled since inlined functions
    // don't appear in the stack trace.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, false);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list_CcTestExtensionId {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    let mut context_scope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut context_scope, env);
    let _context_scope = rt::guard(&raw mut context_scope);
    let p_1 = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
    CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut iprofiler = unique_ptr_CpuProfiler::new_default_delete_CpuProfiler_0_CpuProfiler_ptr(p_1);
    let _iprofiler = rt::guard(&raw mut iprofiler);
    ProfilerExtension::internal_set_profiler_CpuProfiler_ptr_9acef(iprofiler.get());
    let script_a = v8_compile_Local_String_(v8_str(c"function a() { startProfiling(); }\n".as_ptr()));
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script_a), env));
    let script_b = v8_compile_Local_String_(v8_str(c"function b() { a(); }\nb();\nstopProfiling();\n".as_ptr()));
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script_b), env));
    let _cmp = CmpEQImpl_i32_i32(1, CpuProfiler::GetProfilesCount(iprofiler.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    let profile = *ProfilerExtension_last_profile.p() as *const crate::include::v8_profiler::CpuProfile;
    let mut current = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    ProfileNode::Print(current as *const ProfileNode, 0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     b
    //       a
    // There can also be:
    //         startProfiling
    // if the sampler managed to get a tick.
    current = PickChild_CpuProfileNode_ptr(current, rt::EMPTY.as_ptr());
    rt::check!(!(current as *mut CpuProfileNode).is_null(), V8_Fatal, c"const_cast<v8::CpuProfileNode*>(current)");
    current = PickChild_CpuProfileNode_ptr(current, c"b".as_ptr());
    rt::check!(!(current as *mut CpuProfileNode).is_null(), V8_Fatal, c"const_cast<v8::CpuProfileNode*>(current)");
    let _cmp = CmpEQImpl_i32_i32(
        Script::ScriptId(v8_Local_Script_c65f6::op_arrow(&raw const script_b)),
        CpuProfileNode::GetScriptId(current),
    );
    rt::check!(_cmp, V8_Fatal, c"script_b->ScriptId() == current->GetScriptId()");
    current = PickChild_CpuProfileNode_ptr(current, c"a".as_ptr());
    rt::check!(!(current as *mut CpuProfileNode).is_null(), V8_Fatal, c"const_cast<v8::CpuProfileNode*>(current)");
    let _cmp = CmpEQImpl_i32_i32(
        Script::ScriptId(v8_Local_Script_c65f6::op_arrow(&raw const script_a)),
        CpuProfileNode::GetScriptId(current),
    );
    rt::check!(_cmp, V8_Fatal, c"script_a->ScriptId() == current->GetScriptId()");
}

pub static register_test_ProfileNodeScriptId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileNodeScriptId() {
    CcTest::ctor(
        register_test_ProfileNodeScriptId.p(),
        Some(TestProfileNodeScriptId),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"ProfileNodeScriptId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ProfileNodeScriptId.p());
}

pub static line_number_test_source_existing_functions: rt::Global<*const i8> = rt::Global::new(
    c"function foo_at_the_first_line() {\n}\nfoo_at_the_first_line();\nfunction lazy_func_at_forth_line() {}\n"
        .as_ptr(),
);

pub static line_number_test_source_profile_time_functions: rt::Global<*const i8> = rt::Global::new(c"// Empty first line\nfunction bar_at_the_second_line() {\n  foo_at_the_first_line();\n}\nbar_at_the_second_line();\nfunction lazy_func_at_6th_line() {}".as_ptr());

pub unsafe fn GetFunctionLineNumber(
    profiler: *mut CpuProfiler,
    env: *mut LocalContext,
    isolate: *mut crate::src::execution::isolate::Isolate,
    name: *const i8,
) -> i32 {
    let instruction_stream_map = Symbolizer::instruction_stream_map(CpuProfiler::symbolizer(profiler));
    let func = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
                    LocalContext::local(env),
                    Local_Value::new_String_(v8_str(name)),
                ),
            ))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let func_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(
            JSFunction::abstract_code_Isolate(func.op_arrow().op_arrow().op_arrow(), isolate).op_arrow(),
        ),
        std::ptr::null_mut::<usize>(),
    );
    if func_entry.is_null() {
        V8_Fatal(c"%s".as_ptr(), rt::va!(name));
    }
    CodeEntry::line_and_column(func_entry).line
}

pub unsafe fn TestLineNumber() {
    CcTest::InitializeVM();
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = CcTest::i_isolate();
    let _test_setup = rt::scoped(TestSetup::new());
    let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
    CompileRun(*line_number_test_source_existing_functions.p());
    rt::large!(profiler, CpuProfiler);
    CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfiler::StartProfiling_i8_ptr(
            profiler,
            c"LineNumber".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal_Context::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    CompileRun(*line_number_test_source_profile_time_functions.p());
    ProfilerEventsProcessor::StopSynchronously(CpuProfiler::processor(profiler));
    let is_lazy: bool = (*v8_flags.p()).lazy.to_bool();
    let _cmp =
        CmpEQImpl_i32_i32(1, GetFunctionLineNumber(profiler, &raw mut env, isolate, c"foo_at_the_first_line".as_ptr()));
    rt::check!(_cmp, V8_Fatal, c"1 == GetFunctionLineNumber(&profiler, &env, isolate, \"foo_at_the_first_line\")");
    let _cmp = CmpEQImpl_i32_i32(
        if is_lazy { 0 } else { 4 },
        GetFunctionLineNumber(profiler, &raw mut env, isolate, c"lazy_func_at_forth_line".as_ptr()),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"is_lazy ? 0 : 4 == GetFunctionLineNumber(&profiler, &env, isolate, \"lazy_func_at_forth_line\")"
    );
    let _cmp = CmpEQImpl_i32_i32(
        2,
        GetFunctionLineNumber(profiler, &raw mut env, isolate, c"bar_at_the_second_line".as_ptr()),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == GetFunctionLineNumber(&profiler, &env, isolate, \"bar_at_the_second_line\")");
    let _cmp = CmpEQImpl_i32_i32(
        if is_lazy { 0 } else { 6 },
        GetFunctionLineNumber(profiler, &raw mut env, isolate, c"lazy_func_at_6th_line".as_ptr()),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"is_lazy ? 0 : 6 == GetFunctionLineNumber(&profiler, &env, isolate, \"lazy_func_at_6th_line\")"
    );
    CpuProfiler::StopProfiling_i8_ptr(profiler, c"LineNumber".as_ptr());
}

pub static register_test_LineNumber: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LineNumber() {
    CcTest::ctor(
        register_test_LineNumber.p(),
        Some(TestLineNumber),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"LineNumber".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_LineNumber.p());
}

pub unsafe fn TestBailoutReason() {
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbofan, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list_CcTestExtensionId {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    let mut context_scope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut context_scope, env);
    let _context_scope = rt::guard(&raw mut context_scope);
    let p_1 = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
    CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut iprofiler = unique_ptr_CpuProfiler::new_default_delete_CpuProfiler_0_CpuProfiler_ptr(p_1);
    let _iprofiler = rt::guard(&raw mut iprofiler);
    ProfilerExtension::internal_set_profiler_CpuProfiler_ptr_9acef(iprofiler.get());
    let _cmp = CmpEQImpl_i32_i32(0, CpuProfiler::GetProfilesCount(iprofiler.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let function: Local_Function =
        CompileRun(c"function Debugger() {\n  startProfiling();\n}Debugger".as_ptr()).As_Function();
    let i_function = Cast_JSFunction_JSReceiver_Handle(
        Utils::OpenHandle_Function_ptr(Local_Function::op_deref(&raw const function), false),
        SourceLocation::CurrentIfDebug(),
    );
    CompileRun(c"%PrepareFunctionForOptimization(Debugger);%OptimizeFunctionOnNextCall(Debugger);%NeverOptimizeFunction(Debugger);Debugger();stopProfiling()".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(1, CpuProfiler::GetProfilesCount(iprofiler.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    let profile = *ProfilerExtension_last_profile.p() as *const crate::include::v8_profiler::CpuProfile;
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let mut current = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    ProfileNode::Print(current as *const ProfileNode, 0);
    // The tree should look like this:
    //  (root)
    //   ""
    //     kOptimizationDisabledForTest
    current = PickChild_CpuProfileNode_ptr(current, rt::EMPTY.as_ptr());
    rt::check!(!(current as *mut CpuProfileNode).is_null(), V8_Fatal, c"const_cast<v8::CpuProfileNode*>(current)");
    current = PickChild_CpuProfileNode_ptr(current, c"Debugger".as_ptr());
    rt::check!(!(current as *mut CpuProfileNode).is_null(), V8_Fatal, c"const_cast<v8::CpuProfileNode*>(current)");
    rt::check!(
        strcmp(c"Optimization is always disabled".as_ptr(), CpuProfileNode::GetBailoutReason(current)) == 0,
        V8_Fatal,
        c"!strcmp(\"Optimization is always disabled\", current->GetBailoutReason())"
    );
}

pub static register_test_BailoutReason: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BailoutReason() {
    CcTest::ctor(
        register_test_BailoutReason.p(),
        Some(TestBailoutReason),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"BailoutReason".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BailoutReason.p());
}

pub unsafe fn TestNodeSourceTypes() {
    let mut tree = rt::room!(ProfileTree);
    ProfileTree::ctor(&raw mut tree, CcTest::i_isolate(), std::ptr::null_mut::<CodeEntryStorage>());
    let _tree = rt::guard(&raw mut tree);
    let mut function_entry = CodeEntry::new(
        log_event_listener_code_tag::kFunction,
        c"function".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _function_entry = rt::guard(&raw mut function_entry);
    {
        let mut t_2 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_1, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_1.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_2 = [&raw mut function_entry];
                    &raw const t_2
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_1.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    let mut builtin_entry = CodeEntry::new(
        log_event_listener_code_tag::kBuiltin,
        c"builtin".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _builtin_entry = rt::guard(&raw mut builtin_entry);
    {
        let mut t_4 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_3, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_3.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_4 = [&raw mut builtin_entry];
                    &raw const t_4
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_3.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    let mut callback_entry = CodeEntry::new(
        log_event_listener_code_tag::kCallback,
        c"callback".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _callback_entry = rt::guard(&raw mut callback_entry);
    {
        let mut t_6 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_5, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_5.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_6 = [&raw mut callback_entry];
                    &raw const t_6
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_5.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    let mut regex_entry = CodeEntry::new(
        log_event_listener_code_tag::kRegExp,
        c"regex".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _regex_entry = rt::guard(&raw mut regex_entry);
    {
        let mut t_8 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_7, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_7.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_8 = [&raw mut regex_entry];
                    &raw const t_8
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_7.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    let mut stub_entry = CodeEntry::new(
        log_event_listener_code_tag::kStub,
        c"stub".as_ptr(),
        *CodeEntry_kEmptyResourceName.p(),
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
        false,
        code_entry_code_type::JS,
    );
    let _stub_entry = rt::guard(&raw mut stub_entry);
    {
        let mut t_10 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_9, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_9.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_10 = [&raw mut stub_entry];
                    &raw const t_10
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_9.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    {
        let mut t_12 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_11, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_11.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_12 = [CodeEntry::gc_entry()];
                    &raw const t_12
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_11.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    {
        let mut t_14 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_13, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_13.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_14 = [CodeEntry::idle_entry()];
                    &raw const t_14
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_13.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    {
        let mut t_16 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_15, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_15.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_16 = [CodeEntry::program_entry()];
                    &raw const t_16
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_15.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    {
        let mut t_18 = rt::room!([*mut CodeEntry; 1]);
        rt::temp!(t_17, vector_CodeEntry_ptr);
        vector_CodeEntry_ptr::ctor(
            t_17.p(),
            initializer_list_CodeEntry_ptr {
                __begin_: {
                    t_18 = [CodeEntry::unresolved_entry()];
                    &raw const t_18
                } as *const *mut CodeEntry,
                __size_: 1,
            },
        );
        ProfileTree::AddPathFromEnd(
            &raw mut tree,
            t_17.live(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            true,
        )
    };
    let root = ProfileTree::root(&raw const tree);
    rt::check!(!root.is_null(), V8_Fatal, c"root");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(root), CpuProfileNode::kInternal);
    rt::check!(_cmp, V8_Fatal, c"root->source_type() == v8::CpuProfileNode::kInternal");
    let function_node = PickChild(root, c"function".as_ptr());
    rt::check!(!function_node.is_null(), V8_Fatal, c"function_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(function_node), CpuProfileNode::kScript);
    rt::check!(_cmp, V8_Fatal, c"function_node->source_type() == v8::CpuProfileNode::kScript");
    let builtin_node = PickChild(root, c"builtin".as_ptr());
    rt::check!(!builtin_node.is_null(), V8_Fatal, c"builtin_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(builtin_node), CpuProfileNode::kBuiltin);
    rt::check!(_cmp, V8_Fatal, c"builtin_node->source_type() == v8::CpuProfileNode::kBuiltin");
    let callback_node = PickChild(root, c"callback".as_ptr());
    rt::check!(!callback_node.is_null(), V8_Fatal, c"callback_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(callback_node), CpuProfileNode::kCallback);
    rt::check!(_cmp, V8_Fatal, c"callback_node->source_type() == v8::CpuProfileNode::kCallback");
    let regex_node = PickChild(root, c"regex".as_ptr());
    rt::check!(!regex_node.is_null(), V8_Fatal, c"regex_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(regex_node), CpuProfileNode::kInternal);
    rt::check!(_cmp, V8_Fatal, c"regex_node->source_type() == v8::CpuProfileNode::kInternal");
    let stub_node = PickChild(root, c"stub".as_ptr());
    rt::check!(!stub_node.is_null(), V8_Fatal, c"stub_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(stub_node), CpuProfileNode::kInternal);
    rt::check!(_cmp, V8_Fatal, c"stub_node->source_type() == v8::CpuProfileNode::kInternal");
    let gc_node = PickChild(root, c"(garbage collector)".as_ptr());
    rt::check!(!gc_node.is_null(), V8_Fatal, c"gc_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(gc_node), CpuProfileNode::kInternal);
    rt::check!(_cmp, V8_Fatal, c"gc_node->source_type() == v8::CpuProfileNode::kInternal");
    let idle_node = PickChild(root, c"(idle)".as_ptr());
    rt::check!(!idle_node.is_null(), V8_Fatal, c"idle_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(idle_node), CpuProfileNode::kInternal);
    rt::check!(_cmp, V8_Fatal, c"idle_node->source_type() == v8::CpuProfileNode::kInternal");
    let program_node = PickChild(root, c"(program)".as_ptr());
    rt::check!(!program_node.is_null(), V8_Fatal, c"program_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(program_node), CpuProfileNode::kInternal);
    rt::check!(_cmp, V8_Fatal, c"program_node->source_type() == v8::CpuProfileNode::kInternal");
    let unresolved_node = PickChild(root, c"(unresolved function)".as_ptr());
    rt::check!(!unresolved_node.is_null(), V8_Fatal, c"unresolved_node");
    let _cmp = CmpEQImpl_SourceType_SourceType(ProfileNode::source_type(unresolved_node), CpuProfileNode::kUnresolved);
    rt::check!(_cmp, V8_Fatal, c"unresolved_node->source_type() == v8::CpuProfileNode::kUnresolved");
}

pub static register_test_NodeSourceTypes: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NodeSourceTypes() {
    CcTest::ctor(
        register_test_NodeSourceTypes.p(),
        Some(TestNodeSourceTypes),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"NodeSourceTypes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_NodeSourceTypes.p());
}

pub unsafe fn TestCodeMapRemoveCode() {
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let entry = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1000), entry, 0x100);
    rt::check!(
        InstructionStreamMap::RemoveCode(&raw mut instruction_stream_map, entry),
        V8_Fatal,
        c"instruction_stream_map.RemoveCode(entry)"
    );
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1000),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1000))"
    );
    // Test that when two entries share the same address, we remove only the
    // entry that we desired to.
    let colliding_entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let colliding_entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1000), colliding_entry1, 0x100);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1000), colliding_entry2, 0x100);
    rt::check!(
        InstructionStreamMap::RemoveCode(&raw mut instruction_stream_map, colliding_entry1),
        V8_Fatal,
        c"instruction_stream_map.RemoveCode(colliding_entry1)"
    );
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1000),
            std::ptr::null_mut::<usize>(),
        ),
        colliding_entry2,
    );
    rt::check!(_cmp, V8_Fatal, c"instruction_stream_map.FindEntry(ToAddress(0x1000)) == colliding_entry2");
    rt::check!(
        InstructionStreamMap::RemoveCode(&raw mut instruction_stream_map, colliding_entry2),
        V8_Fatal,
        c"instruction_stream_map.RemoveCode(colliding_entry2)"
    );
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1000),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1000))"
    );
}

pub static register_test_CodeMapRemoveCode: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapRemoveCode() {
    CcTest::ctor(
        register_test_CodeMapRemoveCode.p(),
        Some(TestCodeMapRemoveCode),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapRemoveCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CodeMapRemoveCode.p());
}

pub unsafe fn TestCodeMapMoveOverlappingCode() {
    let mut storage = rt::room!(CodeEntryStorage);
    CodeEntryStorage::ctor(&raw mut storage);
    let _storage = rt::guard(&raw mut storage);
    let mut instruction_stream_map = rt::room!(InstructionStreamMap);
    InstructionStreamMap::ctor(&raw mut instruction_stream_map, &raw mut storage);
    let _instruction_stream_map = rt::guard(&raw mut instruction_stream_map);
    let colliding_entry1 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"aaa".as_ptr() as *const [i8; 4],
    );
    let colliding_entry2 = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"bbb".as_ptr() as *const [i8; 4],
    );
    let after_entry = CodeEntryStorage::internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        log_event_listener_code_tag::kFunction,
        c"ccc".as_ptr() as *const [i8; 4],
    );
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1400), colliding_entry1, 0x200);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1400), colliding_entry2, 0x200);
    InstructionStreamMap::AddCode(&raw mut instruction_stream_map, ToAddress(0x1800), after_entry, 0x200);
    let _cmp = CmpEQImpl_usize_usize(CodeEntry::instruction_start(colliding_entry1), ToAddress(0x1400));
    rt::check!(_cmp, V8_Fatal, c"colliding_entry1->instruction_start() == ToAddress(0x1400)");
    let _cmp = CmpEQImpl_usize_usize(CodeEntry::instruction_start(colliding_entry2), ToAddress(0x1400));
    rt::check!(_cmp, V8_Fatal, c"colliding_entry2->instruction_start() == ToAddress(0x1400)");
    let _cmp = CmpEQImpl_usize_usize(CodeEntry::instruction_start(after_entry), ToAddress(0x1800));
    rt::check!(_cmp, V8_Fatal, c"after_entry->instruction_start() == ToAddress(0x1800)");
    rt::check!(
        !InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1400),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"instruction_stream_map.FindEntry(ToAddress(0x1400))"
    );
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1800),
            std::ptr::null_mut::<usize>(),
        ),
        after_entry,
    );
    rt::check!(_cmp, V8_Fatal, c"instruction_stream_map.FindEntry(ToAddress(0x1800)) == after_entry");
    InstructionStreamMap::MoveCode(&raw mut instruction_stream_map, ToAddress(0x1400), ToAddress(0x1600));
    rt::check!(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1400),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map.FindEntry(ToAddress(0x1400))"
    );
    rt::check!(
        !InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1600),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"instruction_stream_map.FindEntry(ToAddress(0x1600))"
    );
    let _cmp = CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(
        InstructionStreamMap::FindEntry(
            &raw mut instruction_stream_map,
            ToAddress(0x1800),
            std::ptr::null_mut::<usize>(),
        ),
        after_entry,
    );
    rt::check!(_cmp, V8_Fatal, c"instruction_stream_map.FindEntry(ToAddress(0x1800)) == after_entry");
    let _cmp = CmpEQImpl_usize_usize(CodeEntry::instruction_start(colliding_entry1), ToAddress(0x1600));
    rt::check!(_cmp, V8_Fatal, c"colliding_entry1->instruction_start() == ToAddress(0x1600)");
    let _cmp = CmpEQImpl_usize_usize(CodeEntry::instruction_start(colliding_entry2), ToAddress(0x1600));
    rt::check!(_cmp, V8_Fatal, c"colliding_entry2->instruction_start() == ToAddress(0x1600)");
    let _cmp = CmpEQImpl_usize_usize(CodeEntry::instruction_start(after_entry), ToAddress(0x1800));
    rt::check!(_cmp, V8_Fatal, c"after_entry->instruction_start() == ToAddress(0x1800)");
}

pub static register_test_CodeMapMoveOverlappingCode: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapMoveOverlappingCode() {
    CcTest::ctor(
        register_test_CodeMapMoveOverlappingCode.p(),
        Some(TestCodeMapMoveOverlappingCode),
        c"../../test/cctest/test-profile-generator.cc".as_ptr(),
        c"CodeMapMoveOverlappingCode".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_CodeMapMoveOverlappingCode.p());
}
