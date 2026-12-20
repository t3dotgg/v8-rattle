// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-scopes-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_object;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_profiler::HeapSnapshotOptions;
use crate::include::v8_promise::{Promise, PromiseState};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, Module, NoCacheReason, ScriptCompiler, ScriptCompilerSource,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::initializer_list::{InitializerListI32Pair, initializer_list};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrHeapSnapshotScopesTestBasicTest, UniquePtrHeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest,
    UniquePtrHeapSnapshotScopesTestCapturedThisMultipleUsesTest, UniquePtrHeapSnapshotScopesTestCapturedThisTest,
    UniquePtrHeapSnapshotScopesTestCatchTest, UniquePtrHeapSnapshotScopesTestClassFieldInitializerTest,
    UniquePtrHeapSnapshotScopesTestClassMethodsTest, UniquePtrHeapSnapshotScopesTestClassPrivateFieldsTest,
    UniquePtrHeapSnapshotScopesTestClassicForLoopTest, UniquePtrHeapSnapshotScopesTestClosesOverVariableTest,
    UniquePtrHeapSnapshotScopesTestDestructuringCapturedTest,
    UniquePtrHeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest,
    UniquePtrHeapSnapshotScopesTestEvalScriptTest, UniquePtrHeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest,
    UniquePtrHeapSnapshotScopesTestForOfBodyScopeTest, UniquePtrHeapSnapshotScopesTestForOfIterationVariableTest,
    UniquePtrHeapSnapshotScopesTestFreeVariablesTest, UniquePtrHeapSnapshotScopesTestFunctionVarCapturedTest,
    UniquePtrHeapSnapshotScopesTestGlobalVariablesTest, UniquePtrHeapSnapshotScopesTestModuleScopeTest,
    UniquePtrHeapSnapshotScopesTestNestedFunctionsTest, UniquePtrHeapSnapshotScopesTestShadowingCapturedTest,
    UniquePtrHeapSnapshotScopesTestStrictEvalScriptTest, UniquePtrHeapSnapshotScopesTestUsesInDifferentClosuresTest,
    UniquePtrHeapSnapshotScopesTestWithStatementTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string, eq};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorHeapGraphEdge, VectorI32PairAllocatorI32, VectorSnapshotScopeId, VectorSnapshotSourceScopeDataAllocator,
    VectorSnapshotSourceScopeDataPtrAllocator, VectorSnapshotSourceScopeDataPtrAllocator_2, VectorSourceScopeInfo,
    VectorSourceScopeUse, VectorStrAllocator, VectorVariableDefinition,
};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_not_null, v8_fatal};
use crate::src::compiler::turboshaft::index::AbslHashValue;
use crate::src::copies::base::logging::cmp_eq_impl_promise_state;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::heap::Heap;
use crate::src::objects::{contexts, string};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_native_context_heap_object;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapGraphEdgeType, HeapSnapshot};
use crate::test_::unittests::copies::lib::iterator::size_snapshot_source_scope_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_i32, cmp_helper_ne_snapshot_source_scope_data,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_heap_snapshot_scopes_test;
use crate::test_::unittests::profiler::heap_snapshot_utils::{get_entry_for_heap_object, get_int_edge, get_named_edge};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapSnapshotSourceScopeData,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapSnapshotSourceScopeData;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorSnapshotScopeId, RawHashSetSnapshotSourceScopeData, ne,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashStateBase, MixingHashState};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne,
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
pub struct SnapshotScopeId {
    pub script_node_index: i32,
    pub scope_id: i32,
}

impl SnapshotScopeId {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_node_index: -1, scope_id: -1 } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.script_node_index == other.script_node_index && self.scope_id == other.scope_id
    }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool {
        if self.script_node_index != other.script_node_index {
            return self.script_node_index < other.script_node_index;
        }
        self.scope_id < other.scope_id
    }
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, s: *const SnapshotScopeId) -> MixingHashState {
    HashStateBase::combine_with_value_i32_i32(h, &raw const (*s).script_node_index, &raw const (*s).scope_id)
}

impl AbslHashValue<SnapshotScopeId> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, s: *const SnapshotScopeId) -> Self { absl_hash_value(h, s) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDefinition {
    pub name: basic_string<i8>,
    pub slot_index: i32,
    pub declaring_scope: SnapshotScopeId,
    pub uses: VectorSnapshotScopeId,
}

impl VariableDefinition {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).slot_index = (*p1).slot_index;
        (*this).declaring_scope = (*p1).declaring_scope;
        (*this).uses = VectorSnapshotScopeId::new_move(&raw mut (*p1).uses);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorSnapshotScopeId::destroy(&raw mut (*this).uses);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*mut VariableDefinition, 0, (), (), (), (), (), (), (), (), (), (), 0> for VariableDefinition {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { VariableDefinition::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for VariableDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariableDefinition::destroy(this) }
}

impl rt::Destroy for VariableDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDefinition) { VariableDefinition::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotSourceScopeData {
    pub script_entry: *const HeapEntry,
    pub script_node_index: i32,
    pub scope_id: i32,
    pub depth: i32,
    pub id: SnapshotScopeId,
    pub parent: *const SnapshotSourceScopeData,
    pub children: VectorSnapshotSourceScopeDataPtrAllocator,
    /// (declaring_scope_id, slot_index)
    pub uses: VectorI32PairAllocatorI32,
    pub variables: VectorVariableDefinition,
}

impl SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorVariableDefinition::destroy_2(&raw mut (*this).variables);
        VectorI32PairAllocatorI32::destroy(&raw mut (*this).uses);
        VectorSnapshotSourceScopeDataPtrAllocator::destroy(&raw mut (*this).children);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for SnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SnapshotSourceScopeData::destroy(this) }
}

impl SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_entry: std::ptr::null::<HeapEntry>(),
            script_node_index: -1,
            scope_id: -1,
            depth: 0,
            id: SnapshotScopeId::new(),
            parent: std::ptr::null::<Self>(),
            children: VectorSnapshotSourceScopeDataPtrAllocator::new(),
            uses: VectorI32PairAllocatorI32::new(),
            variables: VectorVariableDefinition::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            script_entry: (*p1).script_entry,
            script_node_index: (*p1).script_node_index,
            scope_id: (*p1).scope_id,
            depth: (*p1).depth,
            id: (*p1).id,
            parent: (*p1).parent,
            children: VectorSnapshotSourceScopeDataPtrAllocator::new_move(&raw mut (*p1).children),
            uses: VectorI32PairAllocatorI32::new_move(&raw mut (*p1).uses),
            variables: VectorVariableDefinition::new_move(&raw mut (*p1).variables),
        }
    }

    #[inline]
    pub unsafe fn find_variable(this: *const Self, name: *const basic_string<i8>) -> *const VariableDefinition {
        for var in rt::each(
            VectorVariableDefinition::begin_const(&raw const (*this).variables).__i,
            VectorVariableDefinition::end_const(&raw const (*this).variables).__i,
        ) {
            if eq(&raw const (*var).name, name) {
                return var;
            }
        }
        std::ptr::null::<VariableDefinition>()
    }
}

impl rt::Destroy for SnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotSourceScopeData) { SnapshotSourceScopeData::destroy(this) }
}

impl New<*mut SnapshotSourceScopeData, false, (), (), (), false> for SnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { SnapshotSourceScopeData::new_move(p1) }
}

pub unsafe fn assert_uses(
    var: *const VariableDefinition,
    expected_scopes: initializer_list<*const SnapshotSourceScopeData>,
) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<VariableDefinition>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"var".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const var,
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
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    76,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    rt::scoped!(VectorSnapshotScopeId, expected_ids = VectorSnapshotScopeId::new());
    VectorSnapshotScopeId::reserve(&raw mut expected_ids, size_snapshot_source_scope_data(expected_scopes));
    for scope in rt::values(expected_scopes.begin(), expected_scopes.end()) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        VectorSnapshotScopeId::push_back(&raw mut expected_ids, (*scope).id);
    }
    rt::object!(actual_ids = VectorSnapshotScopeId::construct_copy(&raw const (*var).uses));
    sort::<
        __wrap_iter<*mut SnapshotScopeId>,
        *mut SnapshotScopeId,
        __unwrap_iter_impl<__wrap_iter<*mut SnapshotScopeId>>,
    >(VectorSnapshotScopeId::begin(&raw mut expected_ids), VectorSnapshotScopeId::end(&raw mut expected_ids));
    sort::<
        __wrap_iter<*mut SnapshotScopeId>,
        *mut SnapshotScopeId,
        __unwrap_iter_impl<__wrap_iter<*mut SnapshotScopeId>>,
    >(VectorSnapshotScopeId::begin(actual_ids), VectorSnapshotScopeId::end(actual_ids));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<VectorSnapshotScopeId, VectorSnapshotScopeId>(
            &raw mut gtest_ar,
            c"actual_ids".as_ptr(),
            c"expected_ids".as_ptr(),
            actual_ids,
            &raw const expected_ids,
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
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    86,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn link_scopes_and_variables(scopes: *mut VectorSnapshotSourceScopeDataAllocator) {
    rt::scoped!(FlatHashMapSnapshotSourceScopeData, scope_lookup = FlatHashMapSnapshotSourceScopeData::new());
    for scope in rt::each(
        VectorSnapshotSourceScopeDataAllocator::begin(scopes).__i,
        VectorSnapshotSourceScopeDataAllocator::end(scopes).__i,
    ) {
        *RawHashMapSnapshotSourceScopeData::index_key_2::<SnapshotScopeId>(
            &raw mut scope_lookup.base,
            &raw const (*scope).id,
        ) = scope;
    }
    rt::scoped!(
        VectorSnapshotSourceScopeDataPtrAllocator_2,
        ancestor_stack = VectorSnapshotSourceScopeDataPtrAllocator_2::new()
    );
    for scope in rt::each(
        VectorSnapshotSourceScopeDataAllocator::begin(scopes).__i,
        VectorSnapshotSourceScopeDataAllocator::end(scopes).__i,
    ) {
        while VectorSnapshotSourceScopeDataPtrAllocator_2::size(&raw const ancestor_stack) > (*scope).depth as usize {
            VectorSnapshotSourceScopeDataPtrAllocator_2::pop_back(&raw mut ancestor_stack);
        }
        if !VectorSnapshotSourceScopeDataPtrAllocator_2::empty(&raw const ancestor_stack)
            && (**VectorSnapshotSourceScopeDataPtrAllocator_2::back(&raw mut ancestor_stack)).script_node_index
                != (*scope).script_node_index
        {
            VectorSnapshotSourceScopeDataPtrAllocator_2::clear(&raw mut ancestor_stack);
        }
        if !VectorSnapshotSourceScopeDataPtrAllocator_2::empty(&raw const ancestor_stack) {
            (*scope).parent = *VectorSnapshotSourceScopeDataPtrAllocator_2::back(&raw mut ancestor_stack);
            VectorSnapshotSourceScopeDataPtrAllocator::push_back_move_move(
                &raw mut (**VectorSnapshotSourceScopeDataPtrAllocator_2::back(&raw mut ancestor_stack)).children,
                scope,
            );
        }
        VectorSnapshotSourceScopeDataPtrAllocator_2::push_back_move_move(&raw mut ancestor_stack, scope);
        for use_ in rt::each(
            VectorI32PairAllocatorI32::begin(&raw mut (*scope).uses).__i,
            VectorI32PairAllocatorI32::end(&raw mut (*scope).uses).__i,
        ) {
            let decl_id = SnapshotScopeId { script_node_index: (*scope).script_node_index, scope_id: (*use_).first };
            let slot_idx = (*use_).second;
            let it = RawHashSetSnapshotSourceScopeData::find::<
                SnapshotScopeId,
                map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                (),
                (),
                Hash<SnapshotScopeId>,
            >(&raw mut scope_lookup.base.base, &raw const decl_id);
            if ne::<
                FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
            >(
                &raw const it,
                &RawHashSetSnapshotSourceScopeData::end::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(
                    &raw mut scope_lookup.base.base,
                ),
            ) && slot_idx >= 0
                && (slot_idx as usize)
                    < VectorVariableDefinition::size(
                        &raw const (*(*RawHashSetIteratorSnapshotScopeId::arrow(&raw const it)).second).variables,
                    )
            {
                VectorSnapshotScopeId::push_back(
                    &raw mut (*VectorVariableDefinition::index(
                        &raw mut (*(*RawHashSetIteratorSnapshotScopeId::arrow(&raw const it)).second).variables,
                        slot_idx as usize,
                    ))
                    .uses,
                    (*scope).id,
                );
            }
        }
    }
}

pub unsafe fn extract_source_scopes(ret: *mut VectorSnapshotSourceScopeDataAllocator, snapshot: *const HeapSnapshot) {
    *ret = VectorSnapshotSourceScopeDataAllocator::new();
    let _result = rt::guard(ret);
    let scopes = HeapSnapshot::source_scopes(snapshot);
    let context_vars = HeapSnapshot::source_scope_context_vars(snapshot);
    let uses = HeapSnapshot::source_scope_uses(snapshot);
    VectorSnapshotSourceScopeDataAllocator::reserve_5(ret, VectorSourceScopeInfo::size(scopes));
    let mut cv_offset: usize = 0;
    let mut uses_offset: usize = 0;
    for scope in rt::each(VectorSourceScopeInfo::begin_const(scopes).__i, VectorSourceScopeInfo::end_const(scopes).__i)
    {
        rt::scoped!(SnapshotSourceScopeData, data = SnapshotSourceScopeData::new());
        data.script_entry = (*scope).script_entry;
        data.script_node_index =
            if !(*scope).script_entry.is_null() { HeapEntry::index((*scope).script_entry) } else { -1 };
        data.scope_id = (*scope).scope_id;
        data.depth = (*scope).depth;
        data.id = SnapshotScopeId { script_node_index: data.script_node_index, scope_id: data.scope_id };
        VectorVariableDefinition::reserve_2(&raw mut data.variables, (*scope).scope_context_vars_count as usize);
        let mut c: u32 = 0;
        while c < (*scope).scope_context_vars_count {
            {
                rt::temp!(t, VariableDefinition);
                let v = t.p();
                <basic_string<i8>>::construct_with_s(
                    &raw mut (*v).name,
                    *VectorStrAllocator::index_const(context_vars, cv_offset.wrapping_add(c as usize)),
                    rt::zeroed!(allocator<i8>),
                );
                (*v).slot_index = c as i32;
                (*v).declaring_scope = data.id;
                (*v).uses = VectorSnapshotScopeId::new();
                VectorVariableDefinition::push_back_move_move_3(&raw mut data.variables, t.live());
            }
            c += 1;
        }
        cv_offset = cv_offset.wrapping_add((*scope).scope_context_vars_count as usize);
        let mut u: u32 = 0;
        while u < (*scope).scope_uses_count {
            let use_ = VectorSourceScopeUse::index_const(uses, uses_offset.wrapping_add(u as usize));
            VectorI32PairAllocatorI32::push_back_move_move(
                &raw mut data.uses,
                pair::<i32, i32>::with_t1((*use_).declaring_scope_id, (*use_).slot_index),
            );
            u += 1;
        }
        uses_offset = uses_offset.wrapping_add((*scope).scope_uses_count as usize);
        VectorSnapshotSourceScopeDataAllocator::push_back_move_move_6(ret, &raw mut data);
    }
    link_scopes_and_variables(ret);
    core::mem::forget(_result);
}

/// Test fixture for the scope information recorded in heap snapshots. It takes
/// a heap snapshot, extracts its scope tree and provides helpers to look up and
/// validate the scopes of a given closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub snapshot: *mut HeapSnapshot,
    pub scopes: VectorSnapshotSourceScopeDataAllocator,
}

impl HeapSnapshotScopesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const HEAP_SNAPSHOT_SCOPES_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).snapshot = std::ptr::null_mut::<HeapSnapshot>();
        (*this).scopes = VectorSnapshotSourceScopeDataAllocator::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const HEAP_SNAPSHOT_SCOPES_TEST_VTABLE.0.0.slots as *const rt::Table;
        VectorSnapshotSourceScopeDataAllocator::destroy_2(&raw mut (*this).scopes);
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn take_heap_snapshot(this: *mut Self) {
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let options = HeapSnapshotOptions::new();
        (*this).snapshot = HeapProfiler::take_snapshot(heap_profiler, options);
        {
            rt::temp!(t, VectorSnapshotSourceScopeDataAllocator);
            extract_source_scopes(t.p(), (*this).snapshot);
            VectorSnapshotSourceScopeDataAllocator::assign_move_move(&raw mut (*this).scopes, t.live());
        }
    }

    #[inline]
    pub unsafe fn run_js_for_object<T: Copy>(this: *mut Self, source: *const i8) -> DirectHandle<T> {
        let val =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                source,
            );
        DirectHandle::from_handle(cast::<Handle<Object>, Handle<T>, T, Object>(Utils::open_handle_data(
            Local::<Value>::deref(&raw const val) as *const Data,
        )))
    }

    #[inline]
    pub unsafe fn run_js_for_closure(this: *mut Self, source: *const i8) -> DirectHandle<JSFunction> {
        Self::run_js_for_object::<JSFunction>(this, source)
    }

    #[inline]
    pub unsafe fn resolve_module_callback(
        context: Local<Context>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        MaybeLocal::<Module>::new()
    }

    pub unsafe fn resolve_module_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::resolve_module_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn run_module(this: *mut Self, source: *const i8) -> Local<Module> {
        let source_string = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            source,
            NewStringType::Normal,
            -1,
        ));
        rt::local!(
            origin =
                ScriptOrigin::construct(
                    Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(
                        &mut String::new_from_utf8(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            c"module.js".as_ptr(),
                            NewStringType::Normal,
                            -1
                        )
                    )),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    true,
                    Local::<Data>::new()
                )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                source_string,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const module),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Some(Self::resolve_module_callback_plain),
                None
            )),
            c"module->InstantiateModule(context(), ResolveModuleCallback).FromJust()"
        );
        let mut promise = Module::evaluate(
            Local::<Module>::arrow(&raw const module),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(!promise.is_empty(), c"!promise.IsEmpty()");
        let _cmp = cmp_eq_impl_promise_state(
            Promise::state(Local::<Promise>::arrow(&MaybeLocal::<Promise>::to_local_checked(&raw mut promise))),
            PromiseState::Fulfilled,
        );
        rt::check!(_cmp, v8_fatal, c"promise.ToLocalChecked()->State() == v8::Promise::kFulfilled");
        module
    }

    #[inline]
    pub unsafe fn get_module_export(
        this: *mut Self,
        module: Local<Module>,
        export_name: *const i8,
    ) -> DirectHandle<JSFunction> {
        let ns = Module::get_module_namespace(Local::<Module>::arrow(&raw const module), ModuleImportPhase::Evaluation)
            .as_();
        let export_val =
            MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&raw const ns),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(
                    MaybeLocal::<String>::to_local_checked(
                        &mut String::new_from_utf8(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            export_name,
                            NewStringType::Normal,
                            -1,
                        ),
                    ),
                ),
            ));
        DirectHandle::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Utils::open_handle_data(Local::<Value>::deref(&raw const export_val) as *const Data),
        ))
    }

    #[inline]
    pub unsafe fn get_scope_id(this: *mut Self, function: Tagged<JSFunction>) -> SnapshotScopeId {
        let entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), (*this).snapshot, function.base);
        check_not_null!(entry, c"(entry) != nullptr");
        Self::get_scope_id_heap_entry(this, entry)
    }

    #[inline]
    pub unsafe fn get_scope_for_closure(
        this: *mut Self,
        function: Tagged<JSFunction>,
    ) -> *const SnapshotSourceScopeData {
        check_not_null!((*this).snapshot, c"(snapshot_) != nullptr");
        let scope_id = Self::get_scope_id(this, function);
        let scope = Self::find_scope_by_id(this, scope_id);
        check_not_null!(scope, c"(scope) != nullptr");
        scope
    }

    #[inline]
    pub unsafe fn find_scope_with_context_var_in_script(
        this: *const Self,
        scope_in_script: *const SnapshotSourceScopeData,
        var_name: *const basic_string<i8>,
    ) -> *const SnapshotSourceScopeData {
        check_not_null!(scope_in_script, c"(scope_in_script) != nullptr");
        let script_entry = (*scope_in_script).script_entry;
        check_not_null!(script_entry, c"(script_entry) != nullptr");
        for scope in rt::each(
            VectorSnapshotSourceScopeDataAllocator::begin_const(&raw const (*this).scopes).__i,
            VectorSnapshotSourceScopeDataAllocator::end_const(&raw const (*this).scopes).__i,
        ) {
            if (*scope).script_entry == script_entry
                && !SnapshotSourceScopeData::find_variable(scope, var_name).is_null()
            {
                return scope;
            }
        }
        std::ptr::null::<SnapshotSourceScopeData>()
    }

    #[inline]
    pub unsafe fn check_context_slots(this: *mut Self, function: DirectHandle<JSFunction>) {
        Self::check_context_slots_tagged(this, function.deref());
    }

    #[inline]
    pub unsafe fn check_context_slots_tagged(this: *mut Self, function: Tagged<JSFunction>) {
        check_not_null!((*this).snapshot, c"(snapshot_) != nullptr");
        let func_scope = Self::get_scope_for_closure(this, function);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"func_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const func_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut curr_scope = (*func_scope).parent;
        let mut ctx = JSFunction::context(function.arrow());
        while !ctx.base.is_null() && !is_native_context_heap_object(ctx.base) {
            {
                let scope_info = contexts::Context::scope_info(ctx.arrow());
                let ctx_scope_id = ScopeInfo::unique_id_in_script(scope_info.arrow());
                while !curr_scope.is_null() && (*curr_scope).scope_id != ctx_scope_id {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(VectorVariableDefinition::empty(
                                    &raw const (*curr_scope).variables
                                )),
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
                                        __data: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc"
                                            .as_ptr(),
                                        __size: 62,
                                        _of: std::marker::PhantomData,
                                    },
                                    281,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"curr_scope->variables.empty()".as_ptr(),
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
                    curr_scope = (*curr_scope).parent;
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne::<SnapshotSourceScopeData>(
                        &raw mut gtest_ar,
                        c"nullptr".as_ptr(),
                        c"curr_scope".as_ptr(),
                        &std::ptr::null_mut::<rt::c_void>(),
                        &raw const curr_scope,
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                284,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"curr_scope->scope_id".as_ptr(),
                        c"ctx_scope_id".as_ptr(),
                        &raw const (*curr_scope).scope_id,
                        &raw const ctx_scope_id,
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
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                285,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                if VectorVariableDefinition::empty(&raw const (*curr_scope).variables) {
                    // Context variable emission was disabled for this scope (e.g., script
                    // scope, class scope, or a scope containing/enclosing direct eval).
                } else {
                    let local_count = ScopeInfo::context_local_count(scope_info.arrow());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"curr_scope->variables.size()".as_ptr(),
                            c"static_cast<size_t>(local_count)".as_ptr(),
                            &VectorVariableDefinition::size(&raw const (*curr_scope).variables),
                            &(local_count as usize),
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
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    293,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    // Check that the variables from the source scopes match exactly the
                    // order of context fields in the corresponding ScopeInfo.
                    let mut i: i32 = 0;
                    while i < local_count {
                        let var_def =
                            VectorVariableDefinition::index_const(&raw const (*curr_scope).variables, i as usize);
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"var_def.slot_index".as_ptr(),
                                c"i".as_ptr(),
                                &raw const (*var_def).slot_index,
                                &raw const i,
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
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        299,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<basic_string<i8>, *mut i8>(
                                &raw mut gtest_ar,
                                c"var_def.name".as_ptr(),
                                c"scope_info->ContextInlinedLocalName(i)->ToCString().get()".as_ptr(),
                                &raw const (*var_def).name,
                                &rt::scoped(string::String::to_c_string(
                                    ScopeInfo::context_inlined_local_name(scope_info.arrow(), i).arrow(),
                                    std::ptr::null_mut::<usize>(),
                                ))
                                .0
                                .get(),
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
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        301,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        let slot_index = ScopeInfo::context_header_length(scope_info.arrow()).wrapping_add(i);
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            cmp_helper_lt_i32(
                                &raw mut gtest_ar,
                                c"slot_index".as_ptr(),
                                c"ctx->length()".as_ptr(),
                                &raw const slot_index,
                                &contexts::Context::length(ctx.arrow()),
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
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        304,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
                let ctx_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), (*this).snapshot, ctx.base);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne::<HeapEntry>(
                        &raw mut gtest_ar,
                        c"nullptr".as_ptr(),
                        c"ctx_entry".as_ptr(),
                        &std::ptr::null_mut::<rt::c_void>(),
                        &raw const ctx_entry,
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                309,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                rt::scoped!(VectorHeapGraphEdge, context_var_edges = VectorHeapGraphEdge::new());
                let mut i: i32 = 0;
                while i < HeapEntry::children_count(ctx_entry) {
                    let edge = HeapEntry::child_const(ctx_entry, i);
                    if matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::ContextVariable) {
                        VectorHeapGraphEdge::push_back(&raw mut context_var_edges, edge);
                    }
                    i += 1;
                }
                if !VectorVariableDefinition::empty(&raw const (*curr_scope).variables) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"curr_scope->variables.size()".as_ptr(),
                            c"context_var_edges.size()".as_ptr(),
                            &VectorVariableDefinition::size(&raw const (*curr_scope).variables),
                            &VectorHeapGraphEdge::size(&raw const context_var_edges),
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
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    318,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                    let mut i: usize = 0;
                    while i < VectorHeapGraphEdge::size(&raw const context_var_edges) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<basic_string<i8>, *const i8>(
                                &raw mut gtest_ar,
                                c"curr_scope->variables[i].name".as_ptr(),
                                c"context_var_edges[i]->name()".as_ptr(),
                                &raw const (*VectorVariableDefinition::index_const(
                                    &raw const (*curr_scope).variables,
                                    i,
                                ))
                                .name,
                                &HeapGraphEdge::name(*VectorHeapGraphEdge::index(&raw mut context_var_edges, i)),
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
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        321,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if !is_native_context_heap_object(contexts::Context::previous(ctx.arrow()).base) {
                    let prev_edge = get_named_edge(ctx_entry, c"previous".as_ptr());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne::<HeapGraphEdge>(
                            &raw mut gtest_ar,
                            c"nullptr".as_ptr(),
                            c"prev_edge".as_ptr(),
                            &std::ptr::null_mut::<rt::c_void>(),
                            &raw const prev_edge,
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
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    326,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                    let prev_entry =
                        get_entry_for_heap_object(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            (*this).snapshot,
                            contexts::Context::previous(ctx.arrow()).base,
                        );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                            &raw mut gtest_ar,
                            c"prev_entry".as_ptr(),
                            c"prev_edge->to()".as_ptr(),
                            &raw const prev_entry,
                            &HeapGraphEdge::to(prev_edge),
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
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    329,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                curr_scope = (*curr_scope).parent;
            }
            ctx = contexts::Context::previous(ctx.arrow());
        }
        while !curr_scope.is_null() {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(VectorVariableDefinition::empty(
                            &raw const (*curr_scope).variables
                        )),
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
                                __data: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            336,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"curr_scope->variables.empty()".as_ptr(),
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
            curr_scope = (*curr_scope).parent;
        }
    }

    #[inline]
    pub unsafe fn find_scope_by_id(this: *const Self, id: SnapshotScopeId) -> *const SnapshotSourceScopeData {
        for scope in rt::each(
            VectorSnapshotSourceScopeDataAllocator::begin_const(&raw const (*this).scopes).__i,
            VectorSnapshotSourceScopeDataAllocator::end_const(&raw const (*this).scopes).__i,
        ) {
            if (*scope).id.eq(id) {
                return scope;
            }
        }
        std::ptr::null::<SnapshotSourceScopeData>()
    }

    #[inline]
    pub unsafe fn get_scope_id_heap_entry(this: *mut Self, function_entry: *const HeapEntry) -> SnapshotScopeId {
        let shared_edge = get_named_edge(function_entry, c"shared".as_ptr());
        let shared_entry: *const HeapEntry =
            if !shared_edge.is_null() { HeapGraphEdge::to(shared_edge) } else { function_entry };
        let script_edge = get_named_edge(shared_entry, c"script".as_ptr());
        check_not_null!(script_edge, c"(script_edge) != nullptr");
        let script_entry = HeapGraphEdge::to(script_edge) as *const HeapEntry;
        let mut scope_id = get_int_edge(shared_entry, c"scope_id".as_ptr());
        check!(scope_id.base.base.base.base.base.has_value(), c"scope_id.has_value()");
        SnapshotScopeId {
            script_node_index: HeapEntry::index(script_entry),
            scope_id: *optional::<i32>::deref_mut(&raw mut scope_id),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_VTABLE: rt::Const<(rt::VTable<HeapSnapshotScopesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotScopesTestVtable {
            destroy: HeapSnapshotScopesTest::destroy,
            delete: |p0| unsafe {
                HeapSnapshotScopesTest::destroy(p0);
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
pub struct HeapSnapshotScopesTestBasicTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer(a) {\n  let b = 1;\n  b = 2;\n  {\n    let blockScoped = 3;\n    b = blockScoped;\n  }\n  function inner(c) {\n    let d = 2;\n    return a + b + c + d;\n  }\n  return inner;\n}\nouter(10);\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner->script_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const (*inner).script_entry,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"outer->children.size()".as_ptr(),
                &2,
                &VectorSnapshotSourceScopeDataPtrAllocator::size(&raw const (*outer).children),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"inner".as_ptr(),
                c"outer->children[0]".as_ptr(),
                &raw const inner,
                VectorSnapshotSourceScopeDataPtrAllocator::index_const(&raw const (*outer).children, 0),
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let block_scope = *VectorSnapshotSourceScopeDataPtrAllocator::index_const(&raw const (*outer).children, 1);
        let var_a: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let var_b: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        assert_uses(
            var_a,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        // Currently all uses of a context variable are added. Even if its within the
        // defining function.
        assert_uses(
            var_b,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[outer, block_scope, inner] as *const [*const SnapshotSourceScopeData; 3]
                    as *const *const SnapshotSourceScopeData,
                __size: 3,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                373,
            ),
            UniquePtrHeapSnapshotScopesTestBasicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestBasicTest>>(
                    TestFactoryImplVtable::<HeapSnapshotScopesTestBasicTest>::new_heap_snapshot_scopes_test_basic_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestBasicTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestBasicTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestBasicTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestBasicTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestBasicTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestBasicTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_BASIC_TEST_VTABLE: rt::Const<
    (rt::VTable<HeapSnapshotScopesTestBasicTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestBasicTestVtable {
        destroy: HeapSnapshotScopesTestBasicTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClosesOverVariableTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestClosesOverVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let captured = 1;\n  let blockCaptured = 2;\n  let stackOnly = 3;\n  return function inner() {\n    {\n      let blockScoped = 4;\n      blockCaptured += blockScoped;\n    }\n    return captured;\n  };\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"inner_scope->children.size()".as_ptr(),
                &1,
                &VectorSnapshotSourceScopeDataPtrAllocator::size(&raw const (*inner_scope).children),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let block_scope =
            *VectorSnapshotSourceScopeDataPtrAllocator::index_const(&raw const (*inner_scope).children, 0);
        let outer = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        432,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"captured->slot_index".as_ptr(),
                &0,
                &raw const (*captured).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        let block_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"blockCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"block_captured->slot_index".as_ptr(),
                &1,
                &raw const (*block_captured).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        439,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            block_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[block_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"stackOnly\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"stackOnly".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"block_scope->FindVariable(\"blockScoped\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(block_scope, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"blockScoped".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_closes_over_variable_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestClosesOverVariableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClosesOverVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    409,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                409,
            ),
            UniquePtrHeapSnapshotScopesTestClosesOverVariableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestClosesOverVariableTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestClosesOverVariableTest>::new_heap_snapshot_scopes_test_closes_over_variable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestClosesOverVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClosesOverVariableTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestClosesOverVariableTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestClosesOverVariableTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestClosesOverVariableTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestClosesOverVariableTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestClosesOverVariableTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestClosesOverVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestClosesOverVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestClosesOverVariableTestVtable {
        destroy: HeapSnapshotScopesTestClosesOverVariableTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestClosesOverVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestClosesOverVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestUsesInDifferentClosuresTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestUsesInDifferentClosuresTest {
    pub unsafe fn test_body(this: *mut Self) {
        let funcs = HeapSnapshotScopesTest::run_js_for_object::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let captured = 1;\n  function first() {\n    return captured + captured;\n  }\n  const second = () => captured;\n  return [first, second];\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let first_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 0).to_handle_checked()));
        let second_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 1).to_handle_checked()));
        let first =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, first_fn.deref());
        let second =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, second_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"first->parent".as_ptr(),
                c"second->parent".as_ptr(),
                &raw const (*first).parent,
                &raw const (*second).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let outer = (*first).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        assert_uses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[first, first, second] as *const [*const SnapshotSourceScopeData; 3]
                    as *const *const SnapshotSourceScopeData,
                __size: 3,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, first_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, second_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_uses_in_different_closures_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestUsesInDifferentClosuresTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UsesInDifferentClosures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    447,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                447,
            ),
            UniquePtrHeapSnapshotScopesTestUsesInDifferentClosuresTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestUsesInDifferentClosuresTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestUsesInDifferentClosuresTest>::new_heap_snapshot_scopes_test_uses_in_different_closures_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestUsesInDifferentClosuresTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestUsesInDifferentClosuresTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestUsesInDifferentClosuresTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestUsesInDifferentClosuresTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestUsesInDifferentClosuresTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestUsesInDifferentClosuresTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestUsesInDifferentClosuresTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestUsesInDifferentClosuresTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestUsesInDifferentClosuresTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestUsesInDifferentClosuresTestVtable {
        destroy: HeapSnapshotScopesTestUsesInDifferentClosuresTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestUsesInDifferentClosuresTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestUsesInDifferentClosuresTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestFreeVariablesTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestFreeVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let arrow = HeapSnapshotScopesTest::run_js_for_closure(
            this as *mut HeapSnapshotScopesTest,
            c"function outer() {\n  return () => missing + missing;\n}\nouter();\n".as_ptr(),
        );
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow.deref());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorVariableDefinition::empty(
                        &raw const (*arrow_scope).variables
                    )),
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
                            __data: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        487,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"arrow_scope->variables.empty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorI32PairAllocatorI32::empty(
                        &raw const (*arrow_scope).uses
                    )),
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
                            __data: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        488,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"arrow_scope->uses.empty()".as_ptr(),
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
        // Free variable `missing` should not be allocated as a context variable in
        // outer or the arrow function.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"FindScopeWithContextVarInScript(arrow_scope, \"missing\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    HeapSnapshotScopesTest::find_scope_with_context_var_in_script(
                        this as *const HeapSnapshotScopesTest,
                        arrow_scope,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"missing".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                    ),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_free_variables_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestFreeVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FreeVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    478,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                478,
            ),
            UniquePtrHeapSnapshotScopesTestFreeVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestFreeVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestFreeVariablesTest>::new_heap_snapshot_scopes_test_free_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestFreeVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestFreeVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestFreeVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestFreeVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestFreeVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestFreeVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestFreeVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestFreeVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestFreeVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestFreeVariablesTestVtable {
        destroy: HeapSnapshotScopesTestFreeVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestFreeVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestFreeVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestGlobalVariablesTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestGlobalVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"let scriptLet = 1;\nconst scriptConst = 2;\nvar scriptVar = 3;\nfunction inner() {\n  return scriptLet + scriptConst + scriptVar;\n}\ninner;\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        // Script scope contains global lexical variables (let and const) that can be
        // accessed across different scripts, for which uses are not tracked.
        // Therefore, context variables are omitted for script scopes to disable dead
        // context analysis.
        let script_scope = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        514,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"script_scope->depth".as_ptr(),
                &0,
                &raw const (*script_scope).depth,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        515,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*script_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        516,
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
                    assertion_result: AssertionResult::from_bool(VectorVariableDefinition::empty(
                        &raw const (*script_scope).variables
                    )),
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
                            __data: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        517,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"script_scope->variables.empty()".as_ptr(),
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
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_global_variables_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestGlobalVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    496,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrHeapSnapshotScopesTestGlobalVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestGlobalVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestGlobalVariablesTest>::new_heap_snapshot_scopes_test_global_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestGlobalVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestGlobalVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestGlobalVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestGlobalVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestGlobalVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestGlobalVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestGlobalVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestGlobalVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestGlobalVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestGlobalVariablesTestVtable {
        destroy: HeapSnapshotScopesTestGlobalVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestGlobalVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestGlobalVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestFunctionVarCapturedTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestFunctionVarCapturedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  var varCaptured = 1;\n  let letCaptured = 2;\n  const constCaptured = 3;\n  var varUnused = 4;\n  return function inner() {\n    return varCaptured + letCaptured + constCaptured;\n  };\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        538,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"varCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let let_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"letCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let const_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"constCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"varUnused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"varUnused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        assert_uses(
            let_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        assert_uses(
            const_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_function_var_captured_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestFunctionVarCapturedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FunctionVarCaptured".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    521,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                521,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                521,
            ),
            UniquePtrHeapSnapshotScopesTestFunctionVarCapturedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestFunctionVarCapturedTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestFunctionVarCapturedTest>::new_heap_snapshot_scopes_test_function_var_captured_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestFunctionVarCapturedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestFunctionVarCapturedTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestFunctionVarCapturedTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestFunctionVarCapturedTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestFunctionVarCapturedTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestFunctionVarCapturedTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestFunctionVarCapturedTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestFunctionVarCapturedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestFunctionVarCapturedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestFunctionVarCapturedTestVtable {
        destroy: HeapSnapshotScopesTestFunctionVarCapturedTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestFunctionVarCapturedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestFunctionVarCapturedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestForOfBodyScopeTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestForOfBodyScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let closures = HeapSnapshotScopesTest::run_js_for_object::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function makeClosures() {\n  const closures = [];\n  for (const item of [1, 2]) {\n    const captured = {item};\n    const unused = 42;\n    closures.push(function blockInner() {\n      return captured;\n    });\n  }\n  return closures;\n}\nmakeClosures();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let block_inner_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(closures), 0).to_handle_checked()));
        let block_inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, block_inner_fn.deref());
        let body_scope = (*block_inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"body_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const body_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        572,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(body_scope, t.live())
        };
        assert_uses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[block_inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"body_scope->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(body_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // `item` is only used locally to initialize `captured` and is not closed
        // over, so it should not be context-allocated.
        let loop_scope = (*body_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        580,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"loop_scope->FindVariable(\"item\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(loop_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"item".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"FindScopeWithContextVarInScript(body_scope, \"item\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    HeapSnapshotScopesTest::find_scope_with_context_var_in_script(
                        this as *const HeapSnapshotScopesTest,
                        body_scope,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"item".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    ),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, block_inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_for_of_body_scope_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestForOfBodyScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForOfBodyScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    550,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                550,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                550,
            ),
            UniquePtrHeapSnapshotScopesTestForOfBodyScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestForOfBodyScopeTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestForOfBodyScopeTest>::new_heap_snapshot_scopes_test_for_of_body_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestForOfBodyScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestForOfBodyScopeTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestForOfBodyScopeTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestForOfBodyScopeTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestForOfBodyScopeTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestForOfBodyScopeTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestForOfBodyScopeTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestForOfBodyScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestForOfBodyScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestForOfBodyScopeTestVtable {
        destroy: HeapSnapshotScopesTestForOfBodyScopeTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestForOfBodyScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestForOfBodyScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestForOfIterationVariableTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestForOfIterationVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let closures = HeapSnapshotScopesTest::run_js_for_object::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function makeClosures(values) {\n  const closures = [];\n  for (const item of values) {\n    closures.push(() => item);\n  }\n  return closures;\n}\nmakeClosures([1, 2]);\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(closures), 0).to_handle_checked()));
        let arrow =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow_fn.deref());
        let loop_scope = (*arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let item_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"item".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(loop_scope, t.live())
        };
        assert_uses(
            item_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[arrow] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_for_of_iteration_variable_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestForOfIterationVariableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForOfIterationVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    586,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                586,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                586,
            ),
            UniquePtrHeapSnapshotScopesTestForOfIterationVariableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestForOfIterationVariableTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestForOfIterationVariableTest>::new_heap_snapshot_scopes_test_for_of_iteration_variable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestForOfIterationVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestForOfIterationVariableTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestForOfIterationVariableTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestForOfIterationVariableTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestForOfIterationVariableTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestForOfIterationVariableTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestForOfIterationVariableTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestForOfIterationVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestForOfIterationVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestForOfIterationVariableTestVtable {
        destroy: HeapSnapshotScopesTestForOfIterationVariableTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestForOfIterationVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestForOfIterationVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassicForLoopTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestClassicForLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let callbacks = HeapSnapshotScopesTest::run_js_for_object::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function makeCallbacks() {\n  const callbacks = [];\n  for (let index = 0; index < 2; ++index) {\n    callbacks.push(() => index);\n  }\n  return callbacks;\n}\nmakeCallbacks();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(callbacks), 0).to_handle_checked()));
        let arrow =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow_fn.deref());
        let loop_body_scope = (*arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop_body_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_body_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        626,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let index_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(loop_body_scope, t.live())
        };
        // The iteration scope itself uses index (in condition/update), and the
        // inner arrow closure also uses index.
        assert_uses(
            index_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[loop_body_scope, loop_body_scope, arrow] as *const [*const SnapshotSourceScopeData; 3]
                    as *const *const SnapshotSourceScopeData,
                __size: 3,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_classic_for_loop_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestClassicForLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClassicForLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    609,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                609,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                609,
            ),
            UniquePtrHeapSnapshotScopesTestClassicForLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestClassicForLoopTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestClassicForLoopTest>::new_heap_snapshot_scopes_test_classic_for_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestClassicForLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassicForLoopTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestClassicForLoopTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestClassicForLoopTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestClassicForLoopTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestClassicForLoopTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestClassicForLoopTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestClassicForLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestClassicForLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestClassicForLoopTestVtable {
        destroy: HeapSnapshotScopesTestClassicForLoopTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestClassicForLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestClassicForLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestCatchTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function makeHandler() {\n  try {\n    throw new Error('boom');\n  } catch (error) {\n    const detail = error.message;\n    const unused = 42;\n    return function inner() {\n      return [error, detail];\n    };\n  }\n}\nmakeHandler();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        let catch_block = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"catch_block".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const catch_block,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let catch_scope = (*catch_block).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"catch_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const catch_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"catch_block->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(catch_block, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"error".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(catch_scope, t.live())
        };
        let detail_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"detail".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(catch_block, t.live())
        };
        assert_uses(
            error_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[catch_block, inner] as *const [*const SnapshotSourceScopeData; 2]
                    as *const *const SnapshotSourceScopeData,
                __size: 2,
            },
        );
        assert_uses(
            detail_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_catch_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestCatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Catch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    635,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                635,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                635,
            ),
            UniquePtrHeapSnapshotScopesTestCatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestCatchTest>>(
                    TestFactoryImplVtable::<HeapSnapshotScopesTestCatchTest>::new_heap_snapshot_scopes_test_catch_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestCatchTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestCatchTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestCatchTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestCatchTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestCatchTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestCatchTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_VTABLE: rt::Const<
    (rt::VTable<HeapSnapshotScopesTestCatchTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestCatchTestVtable {
        destroy: HeapSnapshotScopesTestCatchTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestNestedFunctionsTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestNestedFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let nested_inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let outerCaptured = 1;\n  return function inner() {\n    let innerCaptured = 2;\n    return function nested_inner() {\n      return outerCaptured + innerCaptured;\n    };\n  };\n}\nouter()();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let nested_inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, nested_inner_fn.deref());
        let inner = (*nested_inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        687,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        689,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"outerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let inner_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"innerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(inner, t.live())
        };
        // inner does not use outerCaptured directly; nested_inner uses both.
        assert_uses(
            outer_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[nested_inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        assert_uses(
            inner_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[nested_inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, nested_inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_nested_functions_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestNestedFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    669,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                669,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                669,
            ),
            UniquePtrHeapSnapshotScopesTestNestedFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestNestedFunctionsTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestNestedFunctionsTest>::new_heap_snapshot_scopes_test_nested_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestNestedFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestNestedFunctionsTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestNestedFunctionsTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestNestedFunctionsTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestNestedFunctionsTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestNestedFunctionsTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestNestedFunctionsTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestNestedFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestNestedFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestNestedFunctionsTestVtable {
        destroy: HeapSnapshotScopesTestNestedFunctionsTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestNestedFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestNestedFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let value = 1;\n  { value++; }\n  return function inner(value) {\n    return value;\n  };\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        // Neither outer's value nor inner's value should be context-allocated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"FindScopeWithContextVarInScript(inner, \"value\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    HeapSnapshotScopesTest::find_scope_with_context_var_in_script(
                        this as *const HeapSnapshotScopesTest,
                        inner,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                    ),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        717,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_block_and_shadowing_no_context_uses_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BlockAndShadowingNoContextUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    702,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                702,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                702,
            ),
            UniquePtrHeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest>::new_heap_snapshot_scopes_test_block_and_shadowing_no_context_uses_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest),
    pub setup:
        unsafe fn(*mut HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTestVtable {
        destroy: HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestShadowingCapturedTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestShadowingCapturedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let arrow_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let value = 1;\n  function inner(value) {\n    return () => value;\n  }\n  return inner(2);\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let arrow =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow_fn.deref());
        let inner = (*arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        738,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"value\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let value_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(inner, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"value_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const value_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        742,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"inner".as_ptr(),
                c"arrow->parent".as_ptr(),
                &raw const inner,
                &raw const (*arrow).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        743,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            value_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[arrow] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_shadowing_captured_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestShadowingCapturedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShadowingCaptured".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    721,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                721,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                721,
            ),
            UniquePtrHeapSnapshotScopesTestShadowingCapturedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestShadowingCapturedTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestShadowingCapturedTest>::new_heap_snapshot_scopes_test_shadowing_captured_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestShadowingCapturedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestShadowingCapturedTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestShadowingCapturedTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestShadowingCapturedTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestShadowingCapturedTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestShadowingCapturedTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestShadowingCapturedTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestShadowingCapturedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestShadowingCapturedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestShadowingCapturedTestVtable {
        destroy: HeapSnapshotScopesTestShadowingCapturedTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestShadowingCapturedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestShadowingCapturedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassMethodsTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestClassMethodsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function outer() {\n  let instanceCaptured = 1;\n  let staticCaptured = 2;\n  let unused = 3;\n  class Target {\n    instanceMethod() {\n      return instanceCaptured;\n    }\n    static staticMethod() {\n      return staticCaptured;\n    }\n  }\n  return Target;\n}\nvar Target = outer();\n".as_ptr());
        let instance_method_fn = HeapSnapshotScopesTest::run_js_for_closure(
            this as *mut HeapSnapshotScopesTest,
            c"new Target().instanceMethod".as_ptr(),
        );
        let static_method_fn = HeapSnapshotScopesTest::run_js_for_closure(
            this as *mut HeapSnapshotScopesTest,
            c"Target.staticMethod".as_ptr(),
        );
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let instance_method = HeapSnapshotScopesTest::get_scope_for_closure(
            this as *mut HeapSnapshotScopesTest,
            instance_method_fn.deref(),
        );
        let static_method = HeapSnapshotScopesTest::get_scope_for_closure(
            this as *mut HeapSnapshotScopesTest,
            static_method_fn.deref(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_snapshot_source_scope_data(
                &raw mut gtest_ar,
                c"instance_method".as_ptr(),
                c"static_method".as_ptr(),
                &raw const instance_method,
                &raw const static_method,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        777,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"instance_method->parent".as_ptr(),
                c"static_method->parent".as_ptr(),
                &raw const (*instance_method).parent,
                &raw const (*static_method).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        778,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let class_scope = (*instance_method).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"class_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const class_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer = (*class_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        783,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let instance_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"instanceCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let static_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"staticCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            instance_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[instance_method] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        assert_uses(
            static_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[static_method] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, instance_method_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, static_method_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_class_methods_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestClassMethodsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClassMethods".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    748,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                748,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                748,
            ),
            UniquePtrHeapSnapshotScopesTestClassMethodsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestClassMethodsTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestClassMethodsTest>::new_heap_snapshot_scopes_test_class_methods_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestClassMethodsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassMethodsTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestClassMethodsTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestClassMethodsTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestClassMethodsTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestClassMethodsTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestClassMethodsTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestClassMethodsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestClassMethodsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestClassMethodsTestVtable {
        destroy: HeapSnapshotScopesTestClassMethodsTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestClassMethodsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestClassMethodsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassFieldInitializerTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestClassFieldInitializerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let arrow = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"class Target {\n  instanceField = (() => {\n    let captured = 1;\n    let unused = 2;\n    return () => captured;\n  })();\n}\nnew Target().instanceField;\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner_arrow =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow.deref());
        let iife = (*inner_arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"iife".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const iife,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(iife, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"iife->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(iife, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_arrow] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_class_field_initializer_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestClassFieldInitializerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClassFieldInitializer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    797,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                797,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                797,
            ),
            UniquePtrHeapSnapshotScopesTestClassFieldInitializerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestClassFieldInitializerTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestClassFieldInitializerTest>::new_heap_snapshot_scopes_test_class_field_initializer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestClassFieldInitializerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassFieldInitializerTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestClassFieldInitializerTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestClassFieldInitializerTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestClassFieldInitializerTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestClassFieldInitializerTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestClassFieldInitializerTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestClassFieldInitializerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestClassFieldInitializerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestClassFieldInitializerTestVtable {
        destroy: HeapSnapshotScopesTestClassFieldInitializerTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestClassFieldInitializerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestClassFieldInitializerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassPrivateFieldsTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestClassPrivateFieldsTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function outer() {\n  let outerCaptured = 1;\n  let outerUnused = 2;\n  class Target {\n    #x = 10;\n    #y = 20;\n    method() {\n      return this.#x + outerCaptured;\n    }\n  }\n  return Target;\n}\nvar Target = outer();\n".as_ptr());
        let method_fn = HeapSnapshotScopesTest::run_js_for_closure(
            this as *mut HeapSnapshotScopesTest,
            c"new Target().method".as_ptr(),
        );
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let method_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, method_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"method_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const method_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        841,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let class_scope = (*method_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"class_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const class_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer_scope = (*class_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"outerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_captured".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_captured,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        850,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Class scopes contain private fields and methods (#x, #y) for which uses
        // across closures are currently not tracked. Therefore, context variables
        // are omitted for class scopes to disable dead context analysis.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"class_scope->FindVariable(\"#x\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(class_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"#x".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"class_scope->FindVariable(\"#y\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(class_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"#y".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        855,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            outer_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[method_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, method_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_class_private_fields_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestClassPrivateFieldsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClassPrivateFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    820,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                820,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                820,
            ),
            UniquePtrHeapSnapshotScopesTestClassPrivateFieldsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestClassPrivateFieldsTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestClassPrivateFieldsTest>::new_heap_snapshot_scopes_test_class_private_fields_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestClassPrivateFieldsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestClassPrivateFieldsTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestClassPrivateFieldsTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestClassPrivateFieldsTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestClassPrivateFieldsTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestClassPrivateFieldsTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestClassPrivateFieldsTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestClassPrivateFieldsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestClassPrivateFieldsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestClassPrivateFieldsTestVtable {
        destroy: HeapSnapshotScopesTestClassPrivateFieldsTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestClassPrivateFieldsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestClassPrivateFieldsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestDestructuringCapturedTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestDestructuringCapturedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let arrow = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let {a, b: [c], d = 4} = {a: 1, b: [2]};\n  let unused = 5;\n  return () => a + c + d;\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow.deref());
        let outer = (*arrow_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let a_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let c_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        let d_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"d".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        880,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            a_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        assert_uses(
            c_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        assert_uses(
            d_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_destructuring_captured_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestDestructuringCapturedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DestructuringCaptured".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    862,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                862,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                862,
            ),
            UniquePtrHeapSnapshotScopesTestDestructuringCapturedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestDestructuringCapturedTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestDestructuringCapturedTest>::new_heap_snapshot_scopes_test_destructuring_captured_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestDestructuringCapturedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestDestructuringCapturedTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestDestructuringCapturedTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestDestructuringCapturedTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestDestructuringCapturedTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestDestructuringCapturedTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestDestructuringCapturedTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestDestructuringCapturedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestDestructuringCapturedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestDestructuringCapturedTestVtable {
        destroy: HeapSnapshotScopesTestDestructuringCapturedTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestDestructuringCapturedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestDestructuringCapturedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestModuleScopeTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestModuleScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let module = HeapSnapshotScopesTest::run_module(this as *mut HeapSnapshotScopesTest, c"let moduleVar = 1;\nlet unused = 2;\nexport function outer() {\n  let outerVar = 3;\n  function inner() {\n    return moduleVar + outerVar;\n  }\n  return inner;\n}\nexport const innerFn = outer();\n".as_ptr());
        let outer_fn =
            HeapSnapshotScopesTest::get_module_export(this as *mut HeapSnapshotScopesTest, module, c"outer".as_ptr());
        let inner_fn =
            HeapSnapshotScopesTest::get_module_export(this as *mut HeapSnapshotScopesTest, module, c"innerFn".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let outer_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, outer_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        909,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        912,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let module_scope = (*outer_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        915,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"module_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*module_scope).scope_id,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        916,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"module_scope->depth".as_ptr(),
                &0,
                &raw const (*module_scope).depth,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        917,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*module_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        918,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"outer_scope".as_ptr(),
                c"inner_scope->parent".as_ptr(),
                &raw const outer_scope,
                &raw const (*inner_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        920,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let module_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"moduleVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(module_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        924,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"module_var->slot_index".as_ptr(),
                &0,
                &raw const (*module_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            module_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        let outer_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"outerVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        929,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"outer_var->slot_index".as_ptr(),
                &0,
                &raw const (*outer_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        930,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            outer_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"module_scope->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(module_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        933,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, outer_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_module_scope_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestModuleScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ModuleScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    888,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                888,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                888,
            ),
            UniquePtrHeapSnapshotScopesTestModuleScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestModuleScopeTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestModuleScopeTest>::new_heap_snapshot_scopes_test_module_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestModuleScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestModuleScopeTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestModuleScopeTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestModuleScopeTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestModuleScopeTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestModuleScopeTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestModuleScopeTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestModuleScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestModuleScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestModuleScopeTestVtable {
        destroy: HeapSnapshotScopesTestModuleScopeTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestModuleScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestModuleScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestCapturedThisTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestCapturedThisTest {
    pub unsafe fn test_body(this: *mut Self) {
        let funcs = HeapSnapshotScopesTest::run_js_for_object::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  const first = () => this;\n  const second = () => this;\n  return [first, second];\n}\nouter.call({a: 1});\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let first_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 0).to_handle_checked()));
        let second_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 1).to_handle_checked()));
        let first_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, first_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"first_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const first_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        955,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let second_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, second_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"second_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const second_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        957,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"first_scope->parent".as_ptr(),
                c"second_scope->parent".as_ptr(),
                &raw const (*first_scope).parent,
                &raw const (*second_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        959,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let outer_scope = (*first_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        961,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let this_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"this".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"this_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const this_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        964,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"this_var->slot_index".as_ptr(),
                &0,
                &raw const (*this_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        965,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            this_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[first_scope, second_scope] as *const [*const SnapshotSourceScopeData; 2]
                    as *const *const SnapshotSourceScopeData,
                __size: 2,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, first_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, second_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_captured_this_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestCapturedThisTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CapturedThis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    938,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                938,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                938,
            ),
            UniquePtrHeapSnapshotScopesTestCapturedThisTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestCapturedThisTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestCapturedThisTest>::new_heap_snapshot_scopes_test_captured_this_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestCapturedThisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestCapturedThisTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestCapturedThisTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestCapturedThisTestVtable {
        destroy: HeapSnapshotScopesTestCapturedThisTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestCapturedThisTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestCapturedThisTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestCapturedThisMultipleUsesTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestCapturedThisMultipleUsesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let arrow_fn = HeapSnapshotScopesTest::run_js_for_closure(
            this as *mut HeapSnapshotScopesTest,
            c"function outer() {\n  return () => [this, this];\n}\nouter.call({a: 1});\n".as_ptr(),
        );
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, arrow_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"arrow_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const arrow_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        982,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer_scope = (*arrow_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let this_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"this".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"this_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const this_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        988,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"this_var->slot_index".as_ptr(),
                &0,
                &raw const (*this_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        989,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The arrow function is only recorded once here (not both uses).
        assert_uses(
            this_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_captured_this_multiple_uses_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestCapturedThisMultipleUsesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CapturedThisMultipleUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    972,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                972,
            ),
            UniquePtrHeapSnapshotScopesTestCapturedThisMultipleUsesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestCapturedThisMultipleUsesTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestCapturedThisMultipleUsesTest>::new_heap_snapshot_scopes_test_captured_this_multiple_uses_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestCapturedThisMultipleUsesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestCapturedThisMultipleUsesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisMultipleUsesTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisMultipleUsesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisMultipleUsesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisMultipleUsesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisMultipleUsesTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestCapturedThisMultipleUsesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestCapturedThisMultipleUsesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestCapturedThisMultipleUsesTestVtable {
        destroy: HeapSnapshotScopesTestCapturedThisMultipleUsesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestCapturedThisMultipleUsesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestCapturedThisMultipleUsesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestEvalScriptTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestEvalScriptTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"eval(\n    'function evalOuter() {\\n' +\n    '  let evalVar = 1;\\n' +\n    '  let unused = 2;\\n' +\n    '  return function evalInner() {\\n' +\n    '    return evalVar;\\n' +\n    '  };\\n' +\n    '}\\n' +\n    'evalOuter();\\n');\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1011,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1014,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let eval_scope = (*outer_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1017,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"eval_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*eval_scope).scope_id,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1018,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_scope->depth".as_ptr(),
                &0,
                &raw const (*eval_scope).depth,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1019,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*eval_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1020,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let eval_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"evalVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1023,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_var->slot_index".as_ptr(),
                &0,
                &raw const (*eval_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1024,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            eval_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer_scope->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1026,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_eval_script_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestEvalScriptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EvalScript".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    996,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                996,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                996,
            ),
            UniquePtrHeapSnapshotScopesTestEvalScriptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestEvalScriptTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestEvalScriptTest>::new_heap_snapshot_scopes_test_eval_script_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestEvalScriptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestEvalScriptTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestEvalScriptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestEvalScriptTestVtable {
        destroy: HeapSnapshotScopesTestEvalScriptTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestEvalScriptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestEvalScriptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let outerVar = 1;\n  return eval(\n      'let evalVar = 2;\\n' +\n      'function inner() {\\n' +\n      '  return outerVar + evalVar;\\n' +\n      '}\\n' +\n      'inner;\\n');\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1047,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let eval_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1050,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"eval_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*eval_scope).scope_id,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1051,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_scope->depth".as_ptr(),
                &0,
                &raw const (*eval_scope).depth,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1052,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*eval_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1053,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let eval_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"evalVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(eval_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1056,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_var->slot_index".as_ptr(),
                &0,
                &raw const (*eval_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1057,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            eval_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        let outer_fn =
            HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"outer".as_ptr());
        let outer_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, outer_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1062,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Since outer calls eval directly, variable emission is disabled for its
        // scope to disable dead context analysis.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"outer_scope->variables.size()".as_ptr(),
                &0,
                &VectorVariableDefinition::size(&raw const (*outer_scope).variables),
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1066,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer_scope->FindVariable(\"outerVar\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"outerVar".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1067,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Since eval scripts are parsed self-contained during heap snapshot
        // generation without deserializing the outer ScopeInfo chain, inner only
        // resolves uses of variables declared within the eval script (evalVar).
        // References to outerVar are unresolved / treated as dynamic globals.
        rt::object!(
            expected_uses =
                VectorI32PairAllocatorI32::construct_from_initializer_list_initializer_list_3(InitializerListI32Pair {
                    __begin: &[pair::<i32, i32>::with_t1((*eval_scope).scope_id, (*eval_var).slot_index)]
                        as *const [pair<i32, i32>; 1] as *const pair<i32, i32>,
                    __size: 1
                })
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_vector::<pair<i32, i32>>(
                &raw mut gtest_ar,
                c"inner_scope->uses".as_ptr(),
                c"expected_uses".as_ptr(),
                &raw const (*inner_scope).uses,
                expected_uses,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1076,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, outer_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_eval_script_with_enclosing_scope_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EvalScriptWithEnclosingScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1031,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1031,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1031,
            ),
            UniquePtrHeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest>::new_heap_snapshot_scopes_test_eval_script_with_enclosing_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest),
    pub setup:
        unsafe fn(*mut HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTestVtable {
        destroy: HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestStrictEvalScriptTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestStrictEvalScriptTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Eval inside a strict function inherits strict mode from the caller.
        // In strict mode eval, 'var' declarations are scoped to the eval scope
        // itself rather than leaking out, and can be allocated to context slots.
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  'use strict';\n  return eval(\n      'var evalVar = 1;\\n' +\n      'function inner() {\\n' +\n      '  return evalVar;\\n' +\n      '}\\n' +\n      'inner;\\n');\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let eval_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"eval_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*eval_scope).scope_id,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_scope->depth".as_ptr(),
                &0,
                &raw const (*eval_scope).depth,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*eval_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // In strict eval, 'var evalVar' is a local of the eval scope and allocated
        // to a context slot since 'inner' closes over it.
        let eval_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"evalVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(eval_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_var->slot_index".as_ptr(),
                &0,
                &raw const (*eval_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            eval_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        let outer_fn =
            HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"outer".as_ptr());
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, outer_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_strict_eval_script_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestStrictEvalScriptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StrictEvalScript".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1081,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1081,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1081,
            ),
            UniquePtrHeapSnapshotScopesTestStrictEvalScriptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestStrictEvalScriptTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestStrictEvalScriptTest>::new_heap_snapshot_scopes_test_strict_eval_script_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestStrictEvalScriptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestStrictEvalScriptTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestStrictEvalScriptTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestStrictEvalScriptTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestStrictEvalScriptTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestStrictEvalScriptTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestStrictEvalScriptTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestStrictEvalScriptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestStrictEvalScriptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestStrictEvalScriptTestVtable {
        destroy: HeapSnapshotScopesTestStrictEvalScriptTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestStrictEvalScriptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestStrictEvalScriptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that direct eval in an inner scope disables variable emission
        // for both the inner scope and its enclosing outer scopes, while an
        // unaffected sibling function still has its context variables emitted.
        let funcs = HeapSnapshotScopesTest::run_js_for_object::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function enclosing() {\n  let outerVar = 1;\n  function middle() {\n    let middleVar = 2;\n    eval('middleVar');\n  }\n  function sibling() {\n    let siblingVar = 3;\n    return function innerOfSibling() {\n      return siblingVar;\n    };\n  }\n  middle();\n  const inner = sibling();\n  return [enclosing, middle, sibling, inner];\n}\nenclosing();\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let enclosing_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 0).to_handle_checked()));
        let middle_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 1).to_handle_checked()));
        let sibling_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 2).to_handle_checked()));
        let inner_fn = DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(JSReceiver::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_array(funcs), 3).to_handle_checked()));
        let enclosing_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, enclosing_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"enclosing_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const enclosing_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Both enclosing and middle contain or have inner scope calling eval,
        // so variable emission must be disabled for both.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"enclosing_scope->variables.size()".as_ptr(),
                &0,
                &VectorVariableDefinition::size(&raw const (*enclosing_scope).variables),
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"enclosing_scope->FindVariable(\"outerVar\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(enclosing_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"outerVar".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let middle_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, middle_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"middle_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const middle_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"enclosing_scope".as_ptr(),
                c"middle_scope->parent".as_ptr(),
                &raw const enclosing_scope,
                &raw const (*middle_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"middle_scope->variables.size()".as_ptr(),
                &0,
                &VectorVariableDefinition::size(&raw const (*middle_scope).variables),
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"middle_scope->FindVariable(\"middleVar\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(middle_scope, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"middleVar".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The sibling function does not call eval and none of its inner scopes
        // call eval, so its context variables must still be emitted.
        let sibling_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, sibling_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sibling_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sibling_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"enclosing_scope".as_ptr(),
                c"sibling_scope->parent".as_ptr(),
                &raw const enclosing_scope,
                &raw const (*sibling_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let sibling_var: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"siblingVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(sibling_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sibling_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sibling_var,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sibling_var->slot_index".as_ptr(),
                &0,
                &raw const (*sibling_var).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const SnapshotSourceScopeData, *const SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"sibling_scope".as_ptr(),
                c"inner_scope->parent".as_ptr(),
                &raw const sibling_scope,
                &raw const (*inner_scope).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        assert_uses(
            sibling_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, enclosing_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, middle_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, sibling_fn);
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_direct_eval_disables_variable_emission_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DirectEvalDisablesVariableEmission".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1119,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1119,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1119,
            ),
            UniquePtrHeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest>,
                >(TestFactoryImplVtable::<
                    HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest,
                >::new_heap_snapshot_scopes_test_direct_eval_disables_variable_emission_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest),
    pub setup: unsafe fn(
        *mut HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTestVtable {
        destroy: HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestWithStatementTest {
    pub base: HeapSnapshotScopesTest,
}

impl HeapSnapshotScopesTestWithStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::run_js_for_closure(this as *mut HeapSnapshotScopesTest, c"function outer(obj) {\n  let outerCaptured = 1;\n  let outerUnused = 2;\n  with (obj) {\n    return function inner() {\n      return outerCaptured;\n    };\n  }\n}\nouter({a: 10});\n".as_ptr());
        HeapSnapshotScopesTest::take_heap_snapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope =
            HeapSnapshotScopesTest::get_scope_for_closure(this as *mut HeapSnapshotScopesTest, inner_fn.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let with_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"with_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const with_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorVariableDefinition::empty(
                        &raw const (*with_scope).variables
                    )),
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
                            __data: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        1211,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"with_scope->variables.empty()".as_ptr(),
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
        let outer_scope = (*with_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let outer_captured: *const VariableDefinition = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"outerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::find_variable(outer_scope, t.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_captured".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_captured,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"outer_captured->slot_index".as_ptr(),
                &0,
                &raw const (*outer_captured).slot_index,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_mutrtcvoid_const::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer_scope->FindVariable(\"outerUnused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::find_variable(outer_scope, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"outerUnused".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The potential use of outerCaptured should be reported.
        assert_uses(
            outer_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size: 1,
            },
        );
        HeapSnapshotScopesTest::check_context_slots(this as *mut HeapSnapshotScopesTest, inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_with_statement_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotScopesTestWithStatementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WithStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1191,
                );
                t_2.live()
            },
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1191,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1191,
            ),
            UniquePtrHeapSnapshotScopesTestWithStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotScopesTestWithStatementTest>>(TestFactoryImplVtable::<HeapSnapshotScopesTestWithStatementTest>::new_heap_snapshot_scopes_test_with_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTestWithStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapSnapshotScopesTest::construct(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapSnapshotScopesTest::destroy(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTestWithStatementTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTestWithStatementTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTestWithStatementTest),
    pub set_up: unsafe fn(*mut HeapSnapshotScopesTestWithStatementTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotScopesTestWithStatementTest),
    pub test_body: unsafe fn(*mut HeapSnapshotScopesTestWithStatementTest),
    pub setup: unsafe fn(*mut HeapSnapshotScopesTestWithStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTestWithStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTestWithStatementTestVtable {
        destroy: HeapSnapshotScopesTestWithStatementTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotScopesTestWithStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotScopesTestWithStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
