// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-scopes-unittest.cc

use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_context::Context;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_profiler::HeapProfiler_HeapSnapshotOptions;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{
    Module, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b51d_6b51d, __Cr_unique_ptr_c3cd_cc3cd, __Cr_unique_ptr_d145_3d145, __Cr_unique_ptr_f35f_ef35f,
    make_unique_T_712, unique_ptr_39b8, unique_ptr_3a8b, unique_ptr_4e9f, unique_ptr_5a07, unique_ptr_5b92,
    unique_ptr_5c69, unique_ptr_69cc, unique_ptr_6c81, unique_ptr_7524, unique_ptr_75f9, unique_ptr_77d6,
    unique_ptr_7882, unique_ptr_84a0, unique_ptr_98ae, unique_ptr_a051, unique_ptr_a27d, unique_ptr_aa82,
    unique_ptr_e8c1, unique_ptr_ebbb, unique_ptr_f399, unique_ptr_f904,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    vector_SnapshotScopeId, vector_SnapshotSourceScopeData, vector_SnapshotSourceScopeData_ptr, vector_SourceScopeInfo,
    vector_SourceScopeUse, vector_VariableDefinition, vector_const_HeapGraphEdge_ptr, vector_const_i8_ptr, vector_d269,
    vector_pair_i32_i32,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_const_i32_i32};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_object::IsNativeContext_Tagged_HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapSnapshot};
use crate::test_::unittests::copies::lib::__algorithm::sort::sort___wrap_iter_SnapshotScopeId_ptr;
use crate::test_::unittests::copies::lib::__iterator::size::size_a626;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLT_i32_i32, CmpHelperNE_0f38,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_HeapSnapshotScopesTest;
use crate::test_::unittests::profiler::heap_snapshot_utils::{GetEntryFor_Tagged_HeapObject, GetIntEdge, GetNamedEdge};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, flat_hash_map_SnapshotScopeId_3cfc,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_5172;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, raw_hash_set_5a1e, raw_hash_set_5a1e_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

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
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.script_node_index == other.script_node_index && self.scope_id == other.scope_id
    }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool {
        if self.script_node_index != other.script_node_index {
            return self.script_node_index < other.script_node_index;
        }
        self.scope_id < other.scope_id
    }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, s: *const SnapshotScopeId) -> MixingHashState {
    HashStateBase_MixingHashState::combine_i32_i32(h, &raw const (*s).script_node_index, &raw const (*s).scope_id)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDefinition {
    pub name: string,
    pub slot_index: i32,
    pub declaring_scope: SnapshotScopeId,
    pub uses: vector_SnapshotScopeId,
}

impl rt::Destroy for VariableDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDefinition) { VariableDefinition::dtor(this) }
}

impl VariableDefinition {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).slot_index = (*p1).slot_index;
        (*this).declaring_scope = (*p1).declaring_scope;
        (*this).uses = vector_SnapshotScopeId::__Cr_new_T_8c437(&raw mut (*p1).uses);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SnapshotScopeId::__Cr_dtor_6810b(&raw mut (*this).uses);
        string::__Cr_dtor_8796b(&raw mut (*this).name);
    }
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
    pub children: vector_d269,
    /// (declaring_scope_id, slot_index)
    pub uses: vector_pair_i32_i32,
    pub variables: vector_VariableDefinition,
}

impl rt::Destroy for SnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotSourceScopeData) { SnapshotSourceScopeData::dtor(this) }
}

impl SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_VariableDefinition::__Cr_dtor_e7161(&raw mut (*this).variables);
        vector_pair_i32_i32::__Cr_dtor_6810b(&raw mut (*this).uses);
        vector_d269::__Cr_dtor_6810b(&raw mut (*this).children);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_entry: std::ptr::null::<HeapEntry>(),
            script_node_index: -1,
            scope_id: -1,
            depth: 0,
            id: SnapshotScopeId::new(),
            parent: std::ptr::null::<Self>(),
            children: vector_d269::new(),
            uses: vector_pair_i32_i32::new(),
            variables: vector_VariableDefinition::new(),
        }
    }

    #[inline]
    pub unsafe fn new_SnapshotSourceScopeData_ref(p1: *mut Self) -> Self {
        Self {
            script_entry: (*p1).script_entry,
            script_node_index: (*p1).script_node_index,
            scope_id: (*p1).scope_id,
            depth: (*p1).depth,
            id: (*p1).id,
            parent: (*p1).parent,
            children: vector_d269::__Cr_new_T_8c437(&raw mut (*p1).children),
            uses: vector_pair_i32_i32::__Cr_new_T_8c437(&raw mut (*p1).uses),
            variables: vector_VariableDefinition::__Cr_new_T_8c437(&raw mut (*p1).variables),
        }
    }

    #[inline]
    pub unsafe fn FindVariable(this: *const Self, name: *const string) -> *const VariableDefinition {
        for var in rt::each(
            vector_VariableDefinition::begin_const(&raw const (*this).variables).__i_,
            vector_VariableDefinition::end_const(&raw const (*this).variables).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*var).name, name) {
                return var;
            }
        }
        std::ptr::null::<VariableDefinition>()
    }
}

pub unsafe fn AssertUses(
    var: *const VariableDefinition,
    expected_scopes: initializer_list<*const SnapshotSourceScopeData>,
) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"var".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const var,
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
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    76,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let mut expected_ids = vector_SnapshotScopeId::new();
    let _expected_ids = rt::guard(&raw mut expected_ids);
    vector_SnapshotScopeId::__Cr_reserve_usize_4df19(&raw mut expected_ids, size_a626(expected_scopes));
    for scope in rt::values(expected_scopes.begin(), expected_scopes.end()) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        vector_SnapshotScopeId::__Cr_push_back_T_7444b(&raw mut expected_ids, (*scope).id);
    }
    rt::local!(actual_ids, vector_SnapshotScopeId);
    vector_SnapshotScopeId::__Cr_ctor_T_b7b0f(actual_ids, &raw const (*var).uses);
    let _actual_ids = rt::guard(actual_ids);
    sort___wrap_iter_SnapshotScopeId_ptr(
        vector_SnapshotScopeId::begin(&raw mut expected_ids),
        vector_SnapshotScopeId::end(&raw mut expected_ids),
    );
    sort___wrap_iter_SnapshotScopeId_ptr(
        vector_SnapshotScopeId::begin(actual_ids),
        vector_SnapshotScopeId::end(actual_ids),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_03de(
            &raw mut gtest_ar,
            c"actual_ids".as_ptr(),
            c"expected_ids".as_ptr(),
            actual_ids,
            &raw const expected_ids,
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = t_7.live() as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    86,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn LinkScopesAndVariables(scopes: *mut vector_SnapshotSourceScopeData) {
    let mut scope_lookup = flat_hash_map_SnapshotScopeId_3cfc::absl_new_62f29();
    let _scope_lookup = rt::guard(&raw mut scope_lookup);
    for scope in
        rt::each(vector_SnapshotSourceScopeData::begin(scopes).__i_, vector_SnapshotSourceScopeData::end(scopes).__i_)
    {
        *raw_hash_map_5172::op_index_SnapshotScopeId_48db(&raw mut scope_lookup.base, &raw const (*scope).id) = scope;
    }
    let mut ancestor_stack = vector_SnapshotSourceScopeData_ptr::new();
    let _ancestor_stack = rt::guard(&raw mut ancestor_stack);
    for scope in
        rt::each(vector_SnapshotSourceScopeData::begin(scopes).__i_, vector_SnapshotSourceScopeData::end(scopes).__i_)
    {
        while vector_SnapshotSourceScopeData_ptr::size(&raw const ancestor_stack) > (*scope).depth as usize {
            vector_SnapshotSourceScopeData_ptr::__Cr_pop_back_a6347(&raw mut ancestor_stack);
        }
        if !vector_SnapshotSourceScopeData_ptr::empty(&raw const ancestor_stack)
            && (**vector_SnapshotSourceScopeData_ptr::back(&raw mut ancestor_stack)).script_node_index
                != (*scope).script_node_index
        {
            vector_SnapshotSourceScopeData_ptr::__Cr_clear_b473f(&raw mut ancestor_stack);
        }
        if !vector_SnapshotSourceScopeData_ptr::empty(&raw const ancestor_stack) {
            (*scope).parent = *vector_SnapshotSourceScopeData_ptr::back(&raw mut ancestor_stack);
            vector_d269::__Cr_push_back_T_780bf(
                &raw mut (**vector_SnapshotSourceScopeData_ptr::back(&raw mut ancestor_stack)).children,
                scope,
            );
        }
        vector_SnapshotSourceScopeData_ptr::__Cr_push_back_T_780bf(&raw mut ancestor_stack, scope);
        for use_ in rt::each(
            vector_pair_i32_i32::begin(&raw mut (*scope).uses).__i_,
            vector_pair_i32_i32::end(&raw mut (*scope).uses).__i_,
        ) {
            let decl_id = SnapshotScopeId { script_node_index: (*scope).script_node_index, scope_id: (*use_).first };
            let slot_idx = (*use_).second;
            let it = raw_hash_set_5a1e::find_SnapshotScopeId(&raw mut scope_lookup.base.base, &raw const decl_id);
            if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>,
                map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>,
            >(
                &raw const it,
                &raw_hash_set_5a1e::end::<map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>>(
                    &raw mut scope_lookup.base.base,
                ),
            ) && slot_idx >= 0
                && (slot_idx as usize)
                    < vector_VariableDefinition::size(
                        &raw const (*(*raw_hash_set_5a1e_iterator::op_arrow(&raw const it)).second).variables,
                    )
            {
                vector_SnapshotScopeId::__Cr_push_back_T_7444b(
                    &raw mut (*vector_VariableDefinition::op_index(
                        &raw mut (*(*raw_hash_set_5a1e_iterator::op_arrow(&raw const it)).second).variables,
                        slot_idx as usize,
                    ))
                    .uses,
                    (*scope).id,
                );
            }
        }
    }
}

pub unsafe fn ExtractSourceScopes(ret: *mut vector_SnapshotSourceScopeData, snapshot: *const HeapSnapshot) {
    *ret = vector_SnapshotSourceScopeData::new();
    let _result = rt::guard(ret);
    let scopes = HeapSnapshot::source_scopes(snapshot);
    let context_vars = HeapSnapshot::source_scope_context_vars(snapshot);
    let uses = HeapSnapshot::source_scope_uses(snapshot);
    vector_SnapshotSourceScopeData::__Cr_reserve_usize_db69a(ret, vector_SourceScopeInfo::size(scopes));
    let mut cv_offset: usize = 0;
    let mut uses_offset: usize = 0;
    for scope in
        rt::each(vector_SourceScopeInfo::begin_const(scopes).__i_, vector_SourceScopeInfo::end_const(scopes).__i_)
    {
        let mut data = SnapshotSourceScopeData::new();
        let _data = rt::guard(&raw mut data);
        data.script_entry = (*scope).script_entry;
        data.script_node_index =
            if !(*scope).script_entry.is_null() { HeapEntry::index((*scope).script_entry) } else { -1 };
        data.scope_id = (*scope).scope_id;
        data.depth = (*scope).depth;
        data.id = SnapshotScopeId { script_node_index: data.script_node_index, scope_id: data.scope_id };
        vector_VariableDefinition::__Cr_reserve_usize_bf8a9(
            &raw mut data.variables,
            (*scope).scope_context_vars_count as usize,
        );
        let mut c: u32 = 0;
        while c < (*scope).scope_context_vars_count {
            {
                rt::temp!(t_1, VariableDefinition);
                let v_2 = t_1.p();
                string::ctor_0(
                    &raw mut (*v_2).name,
                    *vector_const_i8_ptr::op_index_const(context_vars, cv_offset.wrapping_add(c as usize)),
                    rt::zeroed!(allocator<i8>),
                );
                (*v_2).slot_index = c as i32;
                (*v_2).declaring_scope = data.id;
                (*v_2).uses = vector_SnapshotScopeId::new();
                vector_VariableDefinition::push_back_VariableDefinition_ref(&raw mut data.variables, t_1.live());
            }
            c = c.wrapping_add(1);
        }
        cv_offset = cv_offset.wrapping_add((*scope).scope_context_vars_count as usize);
        let mut u: u32 = 0;
        while u < (*scope).scope_uses_count {
            let use_ = vector_SourceScopeUse::op_index_const(uses, uses_offset.wrapping_add(u as usize));
            vector_pair_i32_i32::__Cr_push_back_T_780bf(
                &raw mut data.uses,
                pair::<i32, i32>::__Cr_new_T_T_141_d5787((*use_).declaring_scope_id, (*use_).slot_index),
            );
            u = u.wrapping_add(1);
        }
        uses_offset = uses_offset.wrapping_add((*scope).scope_uses_count as usize);
        vector_SnapshotSourceScopeData::push_back_SnapshotSourceScopeData_ref(ret, &raw mut data);
    }
    LinkScopesAndVariables(ret);
    core::mem::forget(_result);
}

/// Test fixture for the scope information recorded in heap snapshots. It takes
/// a heap snapshot, extracts its scope tree and provides helpers to look up and
/// validate the scopes of a given closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
    pub snapshot_: *mut HeapSnapshot,
    pub scopes_: vector_SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_VTABLE: rt::Const<(rt::VTable<HeapSnapshotScopesTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotScopesTest_vtable {
            destroy: HeapSnapshotScopesTest::dtor,
            delete: |p0| unsafe {
                HeapSnapshotScopesTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapSnapshotScopesTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const HeapSnapshotScopesTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).snapshot_ = std::ptr::null_mut::<HeapSnapshot>();
        (*this).scopes_ = vector_SnapshotSourceScopeData::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const HeapSnapshotScopesTest_VTABLE.0.0.slots as *const rt::Table;
        vector_SnapshotSourceScopeData::__Cr_dtor_2a7d9(&raw mut (*this).scopes_);
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn TakeHeapSnapshot(this: *mut Self) {
        let heap_profiler =
            Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let options = HeapProfiler_HeapSnapshotOptions::new();
        (*this).snapshot_ = HeapProfiler::TakeSnapshot(heap_profiler, options);
        {
            rt::temp!(t_1, vector_SnapshotSourceScopeData);
            ExtractSourceScopes(t_1.p(), (*this).snapshot_);
            vector_SnapshotSourceScopeData::op_assign_vector_SnapshotSourceScopeData_ref(
                &raw mut (*this).scopes_,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn RunJSForObject<T: Copy>(this: *mut Self, source: *const i8) -> DirectHandle<T> {
        let val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        DirectHandle::<T>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Object, T>(
            Utils::OpenHandle_Data_ptr(Local::<Value>::op_deref(&raw const val) as *const Data, false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn RunJSForClosure(this: *mut Self, source: *const i8) -> DirectHandle<JSFunction> {
        Self::RunJSForObject::<JSFunction>(this, source)
    }

    #[inline]
    pub unsafe fn ResolveModuleCallback(
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        MaybeLocal::<Module>::new()
    }

    pub unsafe fn ResolveModuleCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::ResolveModuleCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn RunModule(this: *mut Self, source: *const i8) -> Local<Module> {
        let source_string = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            source,
            new_string_type::kNormal,
            -1,
        ));
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"module.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source_string,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const module),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Some(Self::ResolveModuleCallback_plain),
                None
            )),
            V8_Fatal,
            c"module->InstantiateModule(context(), ResolveModuleCallback).FromJust()"
        );
        let mut promise = Module::Evaluate(
            Local::<Module>::op_arrow(&raw const module),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        rt::check!(!promise.IsEmpty(), V8_Fatal, c"!promise.IsEmpty()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Promise::State(Local::<Promise>::op_arrow(&MaybeLocal::<Promise>::ToLocalChecked(&raw mut promise))),
            Promise::kFulfilled,
        );
        rt::check!(_cmp, V8_Fatal, c"promise.ToLocalChecked()->State() == v8::Promise::kFulfilled");
        module
    }

    #[inline]
    pub unsafe fn GetModuleExport_JSFunction(
        this: *mut Self,
        module: Local<Module>,
        export_name: *const i8,
    ) -> DirectHandle<JSFunction> {
        let ns =
            Module::GetModuleNamespace(Local::<Module>::op_arrow(&raw const module), module_import_phase::kEvaluation)
                .v8_As_const_432_fa655::<crate::include::v8_object::Object>();
        let export_val =
            MaybeLocal::<Value>::ToLocalChecked(&mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&raw const ns),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    export_name,
                    new_string_type::kNormal,
                    -1,
                ))),
            ));
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSFunction,
        >(
            Utils::OpenHandle_Data_ptr(Local::<Value>::op_deref(&raw const export_val) as *const Data, false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetScopeId_Tagged_JSFunction(
        this: *mut Self,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) -> SnapshotScopeId {
        let entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            (*this).snapshot_,
            function.base,
        );
        rt::check!(!entry.is_null(), V8_Fatal, c"(entry) != nullptr");
        Self::GetScopeId(this, entry)
    }

    #[inline]
    pub unsafe fn GetScopeForClosure(
        this: *mut Self,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) -> *const SnapshotSourceScopeData {
        rt::check!(!(*this).snapshot_.is_null(), V8_Fatal, c"(snapshot_) != nullptr");
        let scope_id = Self::GetScopeId_Tagged_JSFunction(this, function);
        let scope = Self::FindScopeById(this, scope_id);
        rt::check!(!scope.is_null(), V8_Fatal, c"(scope) != nullptr");
        scope
    }

    #[inline]
    pub unsafe fn FindScopeWithContextVarInScript(
        this: *const Self,
        scope_in_script: *const SnapshotSourceScopeData,
        var_name: *const string,
    ) -> *const SnapshotSourceScopeData {
        rt::check!(!scope_in_script.is_null(), V8_Fatal, c"(scope_in_script) != nullptr");
        let script_entry = (*scope_in_script).script_entry;
        rt::check!(!script_entry.is_null(), V8_Fatal, c"(script_entry) != nullptr");
        for scope in rt::each(
            vector_SnapshotSourceScopeData::begin_const(&raw const (*this).scopes_).__i_,
            vector_SnapshotSourceScopeData::end_const(&raw const (*this).scopes_).__i_,
        ) {
            if (*scope).script_entry == script_entry
                && !SnapshotSourceScopeData::FindVariable(scope, var_name).is_null()
            {
                return scope;
            }
        }
        std::ptr::null::<SnapshotSourceScopeData>()
    }

    #[inline]
    pub unsafe fn CheckContextSlots_DirectHandle_JSFunction(this: *mut Self, function: DirectHandle<JSFunction>) {
        Self::CheckContextSlots(this, function.internal_op_deref_const_6bcd5());
    }

    #[inline]
    pub unsafe fn CheckContextSlots(this: *mut Self, function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        rt::check!(!(*this).snapshot_.is_null(), V8_Fatal, c"(snapshot_) != nullptr");
        let func_scope = Self::GetScopeForClosure(this, function);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"func_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const func_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut curr_scope = (*func_scope).parent;
        let mut ctx = JSFunction::context(function.op_arrow());
        while !ctx.base.is_null() && !IsNativeContext_Tagged_HeapObject(ctx.base) {
            {
                let scope_info = crate::src::objects::contexts::Context::scope_info(ctx.op_arrow());
                let ctx_scope_id = ScopeInfo::UniqueIdInScript(scope_info.op_arrow());
                while !curr_scope.is_null() && (*curr_scope).scope_id != ctx_scope_id {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(vector_VariableDefinition::empty(
                                &raw const (*curr_scope).variables,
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
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc"
                                            .as_ptr(),
                                        __size_: 62,
                                        _of: std::marker::PhantomData,
                                    },
                                    281,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_7.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"curr_scope->variables.empty()".as_ptr(),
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
                    curr_scope = (*curr_scope).parent;
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                        &raw mut gtest_ar,
                        c"nullptr".as_ptr(),
                        c"curr_scope".as_ptr(),
                        &std::ptr::null_mut::<rt::c_void>(),
                        &raw const curr_scope,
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
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                284,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"curr_scope->scope_id".as_ptr(),
                        c"ctx_scope_id".as_ptr(),
                        &raw const (*curr_scope).scope_id,
                        &raw const ctx_scope_id,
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
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                285,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
                if vector_VariableDefinition::empty(&raw const (*curr_scope).variables) {
                    // Context variable emission was disabled for this scope (e.g., script
                    // scope, class scope, or a scope containing/enclosing direct eval).
                } else {
                    let local_count = ScopeInfo::ContextLocalCount(scope_info.op_arrow());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"curr_scope->variables.size()".as_ptr(),
                            c"static_cast<size_t>(local_count)".as_ptr(),
                            &vector_VariableDefinition::size(&raw const (*curr_scope).variables),
                            &(local_count as usize),
                        );
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_14, Message);
                                rt::temp!(t_16, AssertHelper);
                                Message::ctor(t_14.p());
                                let a_15 = t_14.live() as *const Message;
                                AssertHelper::ctor(
                                    t_16.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    293,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_16.live(), a_15);
                            }
                        }
                    }
                    // Check that the variables from the source scopes match exactly the
                    // order of context fields in the corresponding ScopeInfo.
                    let mut i: i32 = 0;
                    while i < local_count {
                        let var_def =
                            vector_VariableDefinition::op_index_const(&raw const (*curr_scope).variables, i as usize);
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"var_def.slot_index".as_ptr(),
                                c"i".as_ptr(),
                                &raw const (*var_def).slot_index,
                                &raw const i,
                            );
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_17, Message);
                                    rt::temp!(t_19, AssertHelper);
                                    Message::ctor(t_17.p());
                                    let a_18 = t_17.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_19.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        299,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_19.live(), a_18);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_string_i8_ptr(
                                &raw mut gtest_ar,
                                c"var_def.name".as_ptr(),
                                c"scope_info->ContextInlinedLocalName(i)->ToCString().get()".as_ptr(),
                                &raw const (*var_def).name,
                                &rt::scoped(crate::src::objects::string::String_::ToCString(
                                    ScopeInfo::ContextInlinedLocalName(scope_info.op_arrow(), i).op_arrow(),
                                    std::ptr::null_mut::<usize>(),
                                ))
                                .0
                                .get(),
                            );
                            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_20, Message);
                                    rt::temp!(t_22, AssertHelper);
                                    Message::ctor(t_20.p());
                                    let a_21 = t_20.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_22.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        301,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_22.live(), a_21);
                                }
                            }
                        }
                        let slot_index = ScopeInfo::ContextHeaderLength(scope_info.op_arrow()).wrapping_add(i);
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            CmpHelperLT_i32_i32(
                                &raw mut gtest_ar,
                                c"slot_index".as_ptr(),
                                c"ctx->length()".as_ptr(),
                                &raw const slot_index,
                                &crate::src::objects::contexts::Context::length(ctx.op_arrow()),
                            );
                            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_23, Message);
                                    rt::temp!(t_25, AssertHelper);
                                    Message::ctor(t_23.p());
                                    let a_24 = t_23.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_25.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        304,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_25.live(), a_24);
                                }
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
                let ctx_entry = GetEntryFor_Tagged_HeapObject(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    (*this).snapshot_,
                    ctx.base,
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                        &raw mut gtest_ar,
                        c"nullptr".as_ptr(),
                        c"ctx_entry".as_ptr(),
                        &std::ptr::null_mut::<rt::c_void>(),
                        &raw const ctx_entry,
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_26, Message);
                            rt::temp!(t_28, AssertHelper);
                            Message::ctor(t_26.p());
                            let a_27 = t_26.live() as *const Message;
                            AssertHelper::ctor(
                                t_28.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                309,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_28.live(), a_27);
                        }
                        return;
                    }
                }
                let mut context_var_edges = vector_const_HeapGraphEdge_ptr::new();
                let _context_var_edges = rt::guard(&raw mut context_var_edges);
                let mut i: i32 = 0;
                while i < HeapEntry::children_count(ctx_entry) {
                    let edge = HeapEntry::child_const(ctx_entry, i);
                    if HeapGraphEdge::type_(edge) == HeapGraphEdge::kContextVariable {
                        vector_const_HeapGraphEdge_ptr::__Cr_push_back_T_7444b(&raw mut context_var_edges, edge);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector_VariableDefinition::empty(&raw const (*curr_scope).variables) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"curr_scope->variables.size()".as_ptr(),
                            c"context_var_edges.size()".as_ptr(),
                            &vector_VariableDefinition::size(&raw const (*curr_scope).variables),
                            &vector_const_HeapGraphEdge_ptr::size(&raw const context_var_edges),
                        );
                        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_29, Message);
                                rt::temp!(t_31, AssertHelper);
                                Message::ctor(t_29.p());
                                let a_30 = t_29.live() as *const Message;
                                AssertHelper::ctor(
                                    t_31.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    318,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_31.live(), a_30);
                            }
                            return;
                        }
                    }
                    let mut i: usize = 0;
                    while i < vector_const_HeapGraphEdge_ptr::size(&raw const context_var_edges) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_string_const_i8_ptr(
                                &raw mut gtest_ar,
                                c"curr_scope->variables[i].name".as_ptr(),
                                c"context_var_edges[i]->name()".as_ptr(),
                                &raw const (*vector_VariableDefinition::op_index_const(
                                    &raw const (*curr_scope).variables,
                                    i,
                                ))
                                .name,
                                &HeapGraphEdge::name(*vector_const_HeapGraphEdge_ptr::op_index(
                                    &raw mut context_var_edges,
                                    i,
                                )),
                            );
                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_32, Message);
                                    rt::temp!(t_34, AssertHelper);
                                    Message::ctor(t_32.p());
                                    let a_33 = t_32.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_34.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                        321,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_34.live(), a_33);
                                }
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
                if !IsNativeContext_Tagged_HeapObject(
                    crate::src::objects::contexts::Context::previous(ctx.op_arrow()).base,
                ) {
                    let prev_edge = GetNamedEdge(ctx_entry, c"previous".as_ptr());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                            &raw mut gtest_ar,
                            c"nullptr".as_ptr(),
                            c"prev_edge".as_ptr(),
                            &std::ptr::null_mut::<rt::c_void>(),
                            &raw const prev_edge,
                        );
                        let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_35, Message);
                                rt::temp!(t_37, AssertHelper);
                                Message::ctor(t_35.p());
                                let a_36 = t_35.live() as *const Message;
                                AssertHelper::ctor(
                                    t_37.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    326,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_37.live(), a_36);
                            }
                            return;
                        }
                    }
                    let prev_entry = GetEntryFor_Tagged_HeapObject(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        (*this).snapshot_,
                        crate::src::objects::contexts::Context::previous(ctx.op_arrow()).base,
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                            &raw mut gtest_ar,
                            c"prev_entry".as_ptr(),
                            c"prev_edge->to()".as_ptr(),
                            &raw const prev_entry,
                            &HeapGraphEdge::to(prev_edge),
                        );
                        let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_38, Message);
                                rt::temp!(t_40, AssertHelper);
                                Message::ctor(t_38.p());
                                let a_39 = t_38.live() as *const Message;
                                AssertHelper::ctor(
                                    t_40.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                    329,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_40.live(), a_39);
                            }
                        }
                    }
                }
                curr_scope = (*curr_scope).parent;
            }
            ctx = crate::src::objects::contexts::Context::previous(ctx.op_arrow());
        }
        while !curr_scope.is_null() {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(vector_VariableDefinition::empty(
                        &raw const (*curr_scope).variables,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_44, string);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            336,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_44.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"curr_scope->variables.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_44.live()
                            }),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            curr_scope = (*curr_scope).parent;
        }
    }

    #[inline]
    pub unsafe fn FindScopeById(this: *const Self, id: SnapshotScopeId) -> *const SnapshotSourceScopeData {
        for scope in rt::each(
            vector_SnapshotSourceScopeData::begin_const(&raw const (*this).scopes_).__i_,
            vector_SnapshotSourceScopeData::end_const(&raw const (*this).scopes_).__i_,
        ) {
            if (*scope).id.op_eq(id) {
                return scope;
            }
        }
        std::ptr::null::<SnapshotSourceScopeData>()
    }

    #[inline]
    pub unsafe fn GetScopeId(this: *mut Self, function_entry: *const HeapEntry) -> SnapshotScopeId {
        let shared_edge = GetNamedEdge(function_entry, c"shared".as_ptr());
        let shared_entry: *const HeapEntry =
            if !shared_edge.is_null() { HeapGraphEdge::to(shared_edge) } else { function_entry };
        let script_edge = GetNamedEdge(shared_entry, c"script".as_ptr());
        rt::check!(!script_edge.is_null(), V8_Fatal, c"(script_edge) != nullptr");
        let script_entry = HeapGraphEdge::to(script_edge) as *const HeapEntry;
        let mut scope_id = GetIntEdge(shared_entry, c"scope_id".as_ptr());
        rt::check!(scope_id.base.base.base.base.base.__Cr_has_value_const_bef97(), V8_Fatal, c"scope_id.has_value()");
        SnapshotScopeId {
            script_node_index: HeapEntry::index(script_entry),
            scope_id: *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut scope_id),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_Basic_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_Basic_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_Basic_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_Basic_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_Basic_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_Basic_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_Basic_Test_VTABLE: rt::Const<
    (rt::VTable<HeapSnapshotScopesTest_Basic_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_Basic_Test_vtable {
        destroy: HeapSnapshotScopesTest_Basic_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_Basic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_Basic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_Basic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer(a) {\n  let b = 1;\n  b = 2;\n  {\n    let blockScoped = 3;\n    b = blockScoped;\n  }\n  function inner(c) {\n    let d = 2;\n    return a + b + c + d;\n  }\n  return inner;\n}\nouter(10);\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner->script_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const (*inner).script_entry,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"outer->children.size()".as_ptr(),
                &2,
                &vector_d269::size(&raw const (*outer).children),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"inner".as_ptr(),
                c"outer->children[0]".as_ptr(),
                &raw const inner,
                vector_d269::op_index_const(&raw const (*outer).children, 0),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let block_scope = *vector_d269::op_index_const(&raw const (*outer).children, 1);
        let var_a: *const VariableDefinition = {
            rt::temp!(t_13, string);
            string::ctor_0(t_13.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_13.live())
        };
        let var_b: *const VariableDefinition = {
            rt::temp!(t_14, string);
            string::ctor_0(t_14.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_14.live())
        };
        AssertUses(
            var_a,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        // Currently all uses of a context variable are added. Even if its within the
        // defining function.
        AssertUses(
            var_b,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[outer, block_scope, inner] as *const [*const SnapshotSourceScopeData; 3]
                    as *const *const SnapshotSourceScopeData,
                __size_: 3,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_Basic_Test_test_info_() {
    *HeapSnapshotScopesTest_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b51d_6b51d);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                373,
            ),
            __Cr_unique_ptr_b51d_6b51d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_Basic_Test>>(TestFactoryImpl::<
                    HeapSnapshotScopesTest_Basic_Test,
                >::internal_new_0972a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClosesOverVariable_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClosesOverVariable_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ClosesOverVariable_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ClosesOverVariable_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ClosesOverVariable_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ClosesOverVariable_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ClosesOverVariable_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_ClosesOverVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ClosesOverVariable_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ClosesOverVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ClosesOverVariable_Test_vtable {
        destroy: HeapSnapshotScopesTest_ClosesOverVariable_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ClosesOverVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ClosesOverVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ClosesOverVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ClosesOverVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let captured = 1;\n  let blockCaptured = 2;\n  let stackOnly = 3;\n  return function inner() {\n    {\n      let blockScoped = 4;\n      blockCaptured += blockScoped;\n    }\n    return captured;\n  };\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"inner_scope->children.size()".as_ptr(),
                &1,
                &vector_d269::size(&raw const (*inner_scope).children),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let block_scope = *vector_d269::op_index_const(&raw const (*inner_scope).children, 0);
        let outer = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        432,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t_7, string);
            string::ctor_0(t_7.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_7.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"captured->slot_index".as_ptr(),
                &0,
                &raw const (*captured).slot_index,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        434,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        AssertUses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        let block_captured: *const VariableDefinition = {
            rt::temp!(t_11, string);
            string::ctor_0(t_11.p(), c"blockCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_11.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"block_captured->slot_index".as_ptr(),
                &1,
                &raw const (*block_captured).slot_index,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        439,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        AssertUses(
            block_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[block_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"stackOnly\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer, {
                        string::ctor_0(t_15.p(), c"stackOnly".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    }),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_19, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"block_scope->FindVariable(\"blockScoped\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(block_scope, {
                        string::ctor_0(t_19.p(), c"blockScoped".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_19.live()
                    }),
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ClosesOverVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ClosesOverVariable_Test_test_info_() {
    *HeapSnapshotScopesTest_ClosesOverVariable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e8c1);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClosesOverVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                409,
            ),
            unique_ptr_e8c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ClosesOverVariable_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ClosesOverVariable_Test>::internal_new_4801f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ClosesOverVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_UsesInDifferentClosures_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_UsesInDifferentClosures_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_UsesInDifferentClosures_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_UsesInDifferentClosures_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_UsesInDifferentClosures_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_UsesInDifferentClosures_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_UsesInDifferentClosures_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_UsesInDifferentClosures_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_UsesInDifferentClosures_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_UsesInDifferentClosures_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_UsesInDifferentClosures_Test_vtable {
        destroy: HeapSnapshotScopesTest_UsesInDifferentClosures_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_UsesInDifferentClosures_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_UsesInDifferentClosures_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_UsesInDifferentClosures_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_UsesInDifferentClosures_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let funcs = HeapSnapshotScopesTest::RunJSForObject::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let captured = 1;\n  function first() {\n    return captured + captured;\n  }\n  const second = () => captured;\n  return [first, second];\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let first_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    0,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let second_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    1,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let first = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            first_fn.internal_op_deref_const_6bcd5(),
        );
        let second = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            second_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"first->parent".as_ptr(),
                c"second->parent".as_ptr(),
                &raw const (*first).parent,
                &raw const (*second).parent,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let outer = (*first).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t_7, string);
            string::ctor_0(t_7.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_7.live())
        };
        AssertUses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[first, first, second] as *const [*const SnapshotSourceScopeData; 3]
                    as *const *const SnapshotSourceScopeData,
                __size_: 3,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            first_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            second_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_UsesInDifferentClosures_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_UsesInDifferentClosures_Test_test_info_() {
    *HeapSnapshotScopesTest_UsesInDifferentClosures_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f399);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UsesInDifferentClosures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                447,
            ),
            unique_ptr_f399::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_UsesInDifferentClosures_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_UsesInDifferentClosures_Test>::internal_new_8edb0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_UsesInDifferentClosures_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_FreeVariables_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_FreeVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_FreeVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_FreeVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_FreeVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_FreeVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_FreeVariables_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_FreeVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_FreeVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_FreeVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_FreeVariables_Test_vtable {
        destroy: HeapSnapshotScopesTest_FreeVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_FreeVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_FreeVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_FreeVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_FreeVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let arrow = HeapSnapshotScopesTest::RunJSForClosure(
            this as *mut HeapSnapshotScopesTest,
            c"function outer() {\n  return () => missing + missing;\n}\nouter();\n".as_ptr(),
        );
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_VariableDefinition::empty(
                    &raw const (*arrow_scope).variables,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        487,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"arrow_scope->variables.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_pair_i32_i32::empty(
                    &raw const (*arrow_scope).uses,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        488,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"arrow_scope->uses.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Free variable `missing` should not be allocated as a context variable in
        // outer or the arrow function.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"FindScopeWithContextVarInScript(arrow_scope, \"missing\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    HeapSnapshotScopesTest::FindScopeWithContextVarInScript(
                        this as *const HeapSnapshotScopesTest,
                        arrow_scope,
                        {
                            string::ctor_0(t_9.p(), c"missing".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_9.live()
                        },
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(this as *mut HeapSnapshotScopesTest, arrow);
    }
}

pub static HeapSnapshotScopesTest_FreeVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_FreeVariables_Test_test_info_() {
    *HeapSnapshotScopesTest_FreeVariables_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_39b8);
            string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FreeVariables".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HeapSnapshotScopesTest(),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    478,
                ),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    478,
                ),
                unique_ptr_39b8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_FreeVariables_Test>>(
                        TestFactoryImpl::<HeapSnapshotScopesTest_FreeVariables_Test>::internal_new_7b1a0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotScopesTest_FreeVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_GlobalVariables_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_GlobalVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_GlobalVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_GlobalVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_GlobalVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_GlobalVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_GlobalVariables_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_GlobalVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_GlobalVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_GlobalVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_GlobalVariables_Test_vtable {
        destroy: HeapSnapshotScopesTest_GlobalVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_GlobalVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_GlobalVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_GlobalVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_GlobalVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"let scriptLet = 1;\nconst scriptConst = 2;\nvar scriptVar = 3;\nfunction inner() {\n  return scriptLet + scriptConst + scriptVar;\n}\ninner;\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        // Script scope contains global lexical variables (let and const) that can be
        // accessed across different scripts, for which uses are not tracked.
        // Therefore, context variables are omitted for script scopes to disable dead
        // context analysis.
        let script_scope = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        514,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"script_scope->depth".as_ptr(),
                &0,
                &raw const (*script_scope).depth,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        515,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*script_scope).parent,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_VariableDefinition::empty(
                    &raw const (*script_scope).variables,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        517,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"script_scope->variables.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_GlobalVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_GlobalVariables_Test_test_info_() {
    *HeapSnapshotScopesTest_GlobalVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f35f_ef35f);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                496,
            ),
            __Cr_unique_ptr_f35f_ef35f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_GlobalVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_GlobalVariables_Test>::internal_new_b1be9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_GlobalVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_FunctionVarCaptured_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_FunctionVarCaptured_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_FunctionVarCaptured_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_FunctionVarCaptured_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_FunctionVarCaptured_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_FunctionVarCaptured_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_FunctionVarCaptured_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_FunctionVarCaptured_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_FunctionVarCaptured_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_FunctionVarCaptured_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_FunctionVarCaptured_Test_vtable {
        destroy: HeapSnapshotScopesTest_FunctionVarCaptured_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_FunctionVarCaptured_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_FunctionVarCaptured_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_FunctionVarCaptured_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_FunctionVarCaptured_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  var varCaptured = 1;\n  let letCaptured = 2;\n  const constCaptured = 3;\n  var varUnused = 4;\n  return function inner() {\n    return varCaptured + letCaptured + constCaptured;\n  };\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        538,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let var: *const VariableDefinition = {
            rt::temp!(t_4, string);
            string::ctor_0(t_4.p(), c"varCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_4.live())
        };
        let let_var: *const VariableDefinition = {
            rt::temp!(t_5, string);
            string::ctor_0(t_5.p(), c"letCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_5.live())
        };
        let const_var: *const VariableDefinition = {
            rt::temp!(t_6, string);
            string::ctor_0(t_6.p(), c"constCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_6.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"varUnused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer, {
                        string::ctor_0(t_7.p(), c"varUnused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        AssertUses(
            var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        AssertUses(
            let_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        AssertUses(
            const_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_FunctionVarCaptured_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_FunctionVarCaptured_Test_test_info_() {
    *HeapSnapshotScopesTest_FunctionVarCaptured_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7882);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FunctionVarCaptured".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                521,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                521,
            ),
            unique_ptr_7882::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_FunctionVarCaptured_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_FunctionVarCaptured_Test>::internal_new_daced(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_FunctionVarCaptured_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ForOfBodyScope_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ForOfBodyScope_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ForOfBodyScope_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ForOfBodyScope_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ForOfBodyScope_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ForOfBodyScope_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ForOfBodyScope_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_ForOfBodyScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ForOfBodyScope_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ForOfBodyScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ForOfBodyScope_Test_vtable {
        destroy: HeapSnapshotScopesTest_ForOfBodyScope_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ForOfBodyScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ForOfBodyScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ForOfBodyScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ForOfBodyScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let closures = HeapSnapshotScopesTest::RunJSForObject::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function makeClosures() {\n  const closures = [];\n  for (const item of [1, 2]) {\n    const captured = {item};\n    const unused = 42;\n    closures.push(function blockInner() {\n      return captured;\n    });\n  }\n  return closures;\n}\nmakeClosures();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let block_inner_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(closures),
                    0,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let block_inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            block_inner_fn.internal_op_deref_const_6bcd5(),
        );
        let body_scope = (*block_inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"body_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const body_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        572,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t_4, string);
            string::ctor_0(t_4.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(body_scope, t_4.live())
        };
        AssertUses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[block_inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"body_scope->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(body_scope, {
                        string::ctor_0(t_5.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    }),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        // `item` is only used locally to initialize `captured` and is not closed
        // over, so it should not be context-allocated.
        let loop_scope = (*body_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_scope,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        580,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"loop_scope->FindVariable(\"item\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(loop_scope, {
                        string::ctor_0(t_12.p(), c"item".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_12.live()
                    }),
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"FindScopeWithContextVarInScript(body_scope, \"item\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    HeapSnapshotScopesTest::FindScopeWithContextVarInScript(
                        this as *const HeapSnapshotScopesTest,
                        body_scope,
                        {
                            string::ctor_0(t_16.p(), c"item".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_16.live()
                        },
                    ),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            block_inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ForOfBodyScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ForOfBodyScope_Test_test_info_() {
    *HeapSnapshotScopesTest_ForOfBodyScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f904);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForOfBodyScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                550,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                550,
            ),
            unique_ptr_f904::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ForOfBodyScope_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ForOfBodyScope_Test>::internal_new_02aca(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ForOfBodyScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ForOfIterationVariable_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ForOfIterationVariable_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ForOfIterationVariable_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ForOfIterationVariable_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ForOfIterationVariable_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ForOfIterationVariable_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ForOfIterationVariable_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_ForOfIterationVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ForOfIterationVariable_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ForOfIterationVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ForOfIterationVariable_Test_vtable {
        destroy: HeapSnapshotScopesTest_ForOfIterationVariable_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ForOfIterationVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ForOfIterationVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ForOfIterationVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ForOfIterationVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let closures = HeapSnapshotScopesTest::RunJSForObject::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function makeClosures(values) {\n  const closures = [];\n  for (const item of values) {\n    closures.push(() => item);\n  }\n  return closures;\n}\nmakeClosures([1, 2]);\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(closures),
                    0,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let arrow = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn.internal_op_deref_const_6bcd5(),
        );
        let loop_scope = (*arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let item_var: *const VariableDefinition = {
            rt::temp!(t_4, string);
            string::ctor_0(t_4.p(), c"item".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(loop_scope, t_4.live())
        };
        AssertUses(
            item_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[arrow] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ForOfIterationVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ForOfIterationVariable_Test_test_info_() {
    *HeapSnapshotScopesTest_ForOfIterationVariable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a27d);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForOfIterationVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                586,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                586,
            ),
            unique_ptr_a27d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ForOfIterationVariable_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ForOfIterationVariable_Test>::internal_new_9600f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ForOfIterationVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassicForLoop_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassicForLoop_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ClassicForLoop_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ClassicForLoop_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ClassicForLoop_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ClassicForLoop_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ClassicForLoop_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_ClassicForLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ClassicForLoop_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ClassicForLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ClassicForLoop_Test_vtable {
        destroy: HeapSnapshotScopesTest_ClassicForLoop_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ClassicForLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ClassicForLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ClassicForLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ClassicForLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let callbacks = HeapSnapshotScopesTest::RunJSForObject::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function makeCallbacks() {\n  const callbacks = [];\n  for (let index = 0; index < 2; ++index) {\n    callbacks.push(() => index);\n  }\n  return callbacks;\n}\nmakeCallbacks();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(callbacks),
                    0,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let arrow = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn.internal_op_deref_const_6bcd5(),
        );
        let loop_body_scope = (*arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop_body_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_body_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        626,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let index_var: *const VariableDefinition = {
            rt::temp!(t_4, string);
            string::ctor_0(t_4.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(loop_body_scope, t_4.live())
        };
        // The iteration scope itself uses index (in condition/update), and the
        // inner arrow closure also uses index.
        AssertUses(
            index_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[loop_body_scope, loop_body_scope, arrow] as *const [*const SnapshotSourceScopeData; 3]
                    as *const *const SnapshotSourceScopeData,
                __size_: 3,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ClassicForLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ClassicForLoop_Test_test_info_() {
    *HeapSnapshotScopesTest_ClassicForLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c69);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassicForLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                609,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                609,
            ),
            unique_ptr_5c69::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ClassicForLoop_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ClassicForLoop_Test>::internal_new_2141c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ClassicForLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_Catch_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_Catch_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_Catch_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_Catch_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_Catch_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_Catch_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_Catch_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_Catch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_Catch_Test_VTABLE: rt::Const<
    (rt::VTable<HeapSnapshotScopesTest_Catch_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_Catch_Test_vtable {
        destroy: HeapSnapshotScopesTest_Catch_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_Catch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_Catch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_Catch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_Catch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function makeHandler() {\n  try {\n    throw new Error('boom');\n  } catch (error) {\n    const detail = error.message;\n    const unused = 42;\n    return function inner() {\n      return [error, detail];\n    };\n  }\n}\nmakeHandler();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        let catch_block = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"catch_block".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const catch_block,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let catch_scope = (*catch_block).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"catch_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const catch_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"catch_block->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(catch_block, {
                        string::ctor_0(t_7.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    }),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let error_var: *const VariableDefinition = {
            rt::temp!(t_11, string);
            string::ctor_0(t_11.p(), c"error".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(catch_scope, t_11.live())
        };
        let detail_var: *const VariableDefinition = {
            rt::temp!(t_12, string);
            string::ctor_0(t_12.p(), c"detail".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(catch_block, t_12.live())
        };
        AssertUses(
            error_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[catch_block, inner] as *const [*const SnapshotSourceScopeData; 2]
                    as *const *const SnapshotSourceScopeData,
                __size_: 2,
            },
        );
        AssertUses(
            detail_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_Catch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_Catch_Test_test_info_() {
    *HeapSnapshotScopesTest_Catch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c3cd_cc3cd);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Catch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                635,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                635,
            ),
            __Cr_unique_ptr_c3cd_cc3cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_Catch_Test>>(TestFactoryImpl::<
                    HeapSnapshotScopesTest_Catch_Test,
                >::internal_new_50b05(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_Catch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_NestedFunctions_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_NestedFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_NestedFunctions_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_NestedFunctions_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_NestedFunctions_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_NestedFunctions_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_NestedFunctions_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_NestedFunctions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_NestedFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_NestedFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_NestedFunctions_Test_vtable {
        destroy: HeapSnapshotScopesTest_NestedFunctions_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_NestedFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_NestedFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_NestedFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_NestedFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let nested_inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let outerCaptured = 1;\n  return function inner() {\n    let innerCaptured = 2;\n    return function nested_inner() {\n      return outerCaptured + innerCaptured;\n    };\n  };\n}\nouter()();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let nested_inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            nested_inner_fn.internal_op_deref_const_6bcd5(),
        );
        let inner = (*nested_inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        687,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        689,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let outer_captured: *const VariableDefinition = {
            rt::temp!(t_7, string);
            string::ctor_0(t_7.p(), c"outerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_7.live())
        };
        let inner_captured: *const VariableDefinition = {
            rt::temp!(t_8, string);
            string::ctor_0(t_8.p(), c"innerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(inner, t_8.live())
        };
        // inner does not use outerCaptured directly; nested_inner uses both.
        AssertUses(
            outer_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[nested_inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        AssertUses(
            inner_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[nested_inner] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            nested_inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_NestedFunctions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_NestedFunctions_Test_test_info_() {
    *HeapSnapshotScopesTest_NestedFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ebbb);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                669,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                669,
            ),
            unique_ptr_ebbb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_NestedFunctions_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_NestedFunctions_Test>::internal_new_ca1b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_NestedFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_vtable {
        destroy: HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let value = 1;\n  { value++; }\n  return function inner(value) {\n    return value;\n  };\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        // Neither outer's value nor inner's value should be context-allocated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"FindScopeWithContextVarInScript(inner, \"value\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    HeapSnapshotScopesTest::FindScopeWithContextVarInScript(
                        this as *const HeapSnapshotScopesTest,
                        inner,
                        {
                            string::ctor_0(t_1.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_1.live()
                        },
                    ),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        717,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_test_info_() {
    *HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84a0);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockAndShadowingNoContextUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                702,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                702,
            ),
            unique_ptr_84a0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test>,
                >(TestFactoryImpl::<
                    HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test,
                >::internal_new_c97fc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_BlockAndShadowingNoContextUses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ShadowingCaptured_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ShadowingCaptured_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ShadowingCaptured_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ShadowingCaptured_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ShadowingCaptured_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ShadowingCaptured_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ShadowingCaptured_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_ShadowingCaptured_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ShadowingCaptured_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ShadowingCaptured_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ShadowingCaptured_Test_vtable {
        destroy: HeapSnapshotScopesTest_ShadowingCaptured_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ShadowingCaptured_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ShadowingCaptured_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ShadowingCaptured_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ShadowingCaptured_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let arrow_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let value = 1;\n  function inner(value) {\n    return () => value;\n  }\n  return inner(2);\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let arrow = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn.internal_op_deref_const_6bcd5(),
        );
        let inner = (*arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let outer = (*inner).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        738,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"value\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer, {
                        string::ctor_0(t_7.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    }),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let value_var: *const VariableDefinition = {
            rt::temp!(t_11, string);
            string::ctor_0(t_11.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(inner, t_11.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"value_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const value_var,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        742,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"inner".as_ptr(),
                c"arrow->parent".as_ptr(),
                &raw const inner,
                &raw const (*arrow).parent,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        743,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        AssertUses(
            value_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[arrow] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ShadowingCaptured_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ShadowingCaptured_Test_test_info_() {
    *HeapSnapshotScopesTest_ShadowingCaptured_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a8b);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShadowingCaptured".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                721,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                721,
            ),
            unique_ptr_3a8b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ShadowingCaptured_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ShadowingCaptured_Test>::internal_new_11e38(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ShadowingCaptured_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassMethods_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassMethods_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ClassMethods_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ClassMethods_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ClassMethods_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ClassMethods_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ClassMethods_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_ClassMethods_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ClassMethods_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ClassMethods_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ClassMethods_Test_vtable {
        destroy: HeapSnapshotScopesTest_ClassMethods_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ClassMethods_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ClassMethods_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ClassMethods_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ClassMethods_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function outer() {\n  let instanceCaptured = 1;\n  let staticCaptured = 2;\n  let unused = 3;\n  class Target {\n    instanceMethod() {\n      return instanceCaptured;\n    }\n    static staticMethod() {\n      return staticCaptured;\n    }\n  }\n  return Target;\n}\nvar Target = outer();\n".as_ptr());
        let instance_method_fn = HeapSnapshotScopesTest::RunJSForClosure(
            this as *mut HeapSnapshotScopesTest,
            c"new Target().instanceMethod".as_ptr(),
        );
        let static_method_fn = HeapSnapshotScopesTest::RunJSForClosure(
            this as *mut HeapSnapshotScopesTest,
            c"Target.staticMethod".as_ptr(),
        );
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let instance_method = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            instance_method_fn.internal_op_deref_const_6bcd5(),
        );
        let static_method = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            static_method_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_0f38(
                &raw mut gtest_ar,
                c"instance_method".as_ptr(),
                c"static_method".as_ptr(),
                &raw const instance_method,
                &raw const static_method,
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        777,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"instance_method->parent".as_ptr(),
                c"static_method->parent".as_ptr(),
                &raw const (*instance_method).parent,
                &raw const (*static_method).parent,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        778,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let class_scope = (*instance_method).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"class_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const class_scope,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        let outer = (*class_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        783,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let instance_captured: *const VariableDefinition = {
            rt::temp!(t_13, string);
            string::ctor_0(t_13.p(), c"instanceCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_13.live())
        };
        let static_captured: *const VariableDefinition = {
            rt::temp!(t_14, string);
            string::ctor_0(t_14.p(), c"staticCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_14.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer, {
                        string::ctor_0(t_15.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    }),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        AssertUses(
            instance_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[instance_method] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        AssertUses(
            static_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[static_method] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            instance_method_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            static_method_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ClassMethods_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ClassMethods_Test_test_info_() {
    *HeapSnapshotScopesTest_ClassMethods_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_d145_3d145);
            string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ClassMethods".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HeapSnapshotScopesTest(),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    748,
                ),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    748,
                ),
                __Cr_unique_ptr_d145_3d145::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ClassMethods_Test>>(
                        TestFactoryImpl::<HeapSnapshotScopesTest_ClassMethods_Test>::internal_new_ef88a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotScopesTest_ClassMethods_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassFieldInitializer_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassFieldInitializer_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ClassFieldInitializer_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ClassFieldInitializer_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ClassFieldInitializer_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ClassFieldInitializer_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ClassFieldInitializer_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_ClassFieldInitializer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ClassFieldInitializer_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ClassFieldInitializer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ClassFieldInitializer_Test_vtable {
        destroy: HeapSnapshotScopesTest_ClassFieldInitializer_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ClassFieldInitializer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ClassFieldInitializer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ClassFieldInitializer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ClassFieldInitializer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let arrow = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"class Target {\n  instanceField = (() => {\n    let captured = 1;\n    let unused = 2;\n    return () => captured;\n  })();\n}\nnew Target().instanceField;\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner_arrow = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow.internal_op_deref_const_6bcd5(),
        );
        let iife = (*inner_arrow).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"iife".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const iife,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let captured: *const VariableDefinition = {
            rt::temp!(t_4, string);
            string::ctor_0(t_4.p(), c"captured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(iife, t_4.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"iife->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(iife, {
                        string::ctor_0(t_5.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    }),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        AssertUses(
            captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_arrow] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(this as *mut HeapSnapshotScopesTest, arrow);
    }
}

pub static HeapSnapshotScopesTest_ClassFieldInitializer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ClassFieldInitializer_Test_test_info_() {
    *HeapSnapshotScopesTest_ClassFieldInitializer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa82);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassFieldInitializer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                797,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                797,
            ),
            unique_ptr_aa82::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ClassFieldInitializer_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ClassFieldInitializer_Test>::internal_new_1333c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ClassFieldInitializer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassPrivateFields_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ClassPrivateFields_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ClassPrivateFields_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ClassPrivateFields_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ClassPrivateFields_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ClassPrivateFields_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ClassPrivateFields_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_ClassPrivateFields_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ClassPrivateFields_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ClassPrivateFields_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ClassPrivateFields_Test_vtable {
        destroy: HeapSnapshotScopesTest_ClassPrivateFields_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ClassPrivateFields_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ClassPrivateFields_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ClassPrivateFields_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ClassPrivateFields_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function outer() {\n  let outerCaptured = 1;\n  let outerUnused = 2;\n  class Target {\n    #x = 10;\n    #y = 20;\n    method() {\n      return this.#x + outerCaptured;\n    }\n  }\n  return Target;\n}\nvar Target = outer();\n".as_ptr());
        let method_fn = HeapSnapshotScopesTest::RunJSForClosure(
            this as *mut HeapSnapshotScopesTest,
            c"new Target().method".as_ptr(),
        );
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let method_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            method_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"method_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const method_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        841,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let class_scope = (*method_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"class_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const class_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let outer_scope = (*class_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        let outer_captured: *const VariableDefinition = {
            rt::temp!(t_10, string);
            string::ctor_0(t_10.p(), c"outerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer_scope, t_10.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_captured".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_captured,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        850,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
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
                rt::temp!(t_14, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"class_scope->FindVariable(\"#x\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(class_scope, {
                        string::ctor_0(t_14.p(), c"#x".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_14.live()
                    }),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_18, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"class_scope->FindVariable(\"#y\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(class_scope, {
                        string::ctor_0(t_18.p(), c"#y".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_18.live()
                    }),
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        855,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        AssertUses(
            outer_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[method_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            method_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ClassPrivateFields_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ClassPrivateFields_Test_test_info_() {
    *HeapSnapshotScopesTest_ClassPrivateFields_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a051);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassPrivateFields".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                820,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                820,
            ),
            unique_ptr_a051::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ClassPrivateFields_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_ClassPrivateFields_Test>::internal_new_3cd1b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_ClassPrivateFields_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_DestructuringCaptured_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_DestructuringCaptured_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_DestructuringCaptured_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_DestructuringCaptured_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_DestructuringCaptured_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_DestructuringCaptured_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_DestructuringCaptured_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_DestructuringCaptured_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_DestructuringCaptured_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_DestructuringCaptured_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_DestructuringCaptured_Test_vtable {
        destroy: HeapSnapshotScopesTest_DestructuringCaptured_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_DestructuringCaptured_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_DestructuringCaptured_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_DestructuringCaptured_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_DestructuringCaptured_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let arrow = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let {a, b: [c], d = 4} = {a: 1, b: [2]};\n  let unused = 5;\n  return () => a + c + d;\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow.internal_op_deref_const_6bcd5(),
        );
        let outer = (*arrow_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let a_var: *const VariableDefinition = {
            rt::temp!(t_4, string);
            string::ctor_0(t_4.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_4.live())
        };
        let c_var: *const VariableDefinition = {
            rt::temp!(t_5, string);
            string::ctor_0(t_5.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_5.live())
        };
        let d_var: *const VariableDefinition = {
            rt::temp!(t_6, string);
            string::ctor_0(t_6.p(), c"d".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer, t_6.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer, {
                        string::ctor_0(t_7.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    }),
                );
            }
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
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        880,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        AssertUses(
            a_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        AssertUses(
            c_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        AssertUses(
            d_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(this as *mut HeapSnapshotScopesTest, arrow);
    }
}

pub static HeapSnapshotScopesTest_DestructuringCaptured_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_DestructuringCaptured_Test_test_info_() {
    *HeapSnapshotScopesTest_DestructuringCaptured_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98ae);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DestructuringCaptured".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                862,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                862,
            ),
            unique_ptr_98ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_DestructuringCaptured_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_DestructuringCaptured_Test>::internal_new_f001e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_DestructuringCaptured_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ModuleScope_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_ModuleScope_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_ModuleScope_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_ModuleScope_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_ModuleScope_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_ModuleScope_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_ModuleScope_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_ModuleScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_ModuleScope_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_ModuleScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_ModuleScope_Test_vtable {
        destroy: HeapSnapshotScopesTest_ModuleScope_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_ModuleScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_ModuleScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_ModuleScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_ModuleScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let module = HeapSnapshotScopesTest::RunModule(this as *mut HeapSnapshotScopesTest, c"let moduleVar = 1;\nlet unused = 2;\nexport function outer() {\n  let outerVar = 3;\n  function inner() {\n    return moduleVar + outerVar;\n  }\n  return inner;\n}\nexport const innerFn = outer();\n".as_ptr());
        let outer_fn = HeapSnapshotScopesTest::GetModuleExport_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            module,
            c"outer".as_ptr(),
        );
        let inner_fn = HeapSnapshotScopesTest::GetModuleExport_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            module,
            c"innerFn".as_ptr(),
        );
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let outer_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            outer_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        909,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        912,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let module_scope = (*outer_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module_scope,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        915,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"module_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*module_scope).scope_id,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        916,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"module_scope->depth".as_ptr(),
                &0,
                &raw const (*module_scope).depth,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        917,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*module_scope).parent,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        918,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"outer_scope".as_ptr(),
                c"inner_scope->parent".as_ptr(),
                &raw const outer_scope,
                &raw const (*inner_scope).parent,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        920,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let module_var: *const VariableDefinition = {
            rt::temp!(t_22, string);
            string::ctor_0(t_22.p(), c"moduleVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(module_scope, t_22.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module_var,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        924,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"module_var->slot_index".as_ptr(),
                &0,
                &raw const (*module_var).slot_index,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        AssertUses(
            module_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        let outer_var: *const VariableDefinition = {
            rt::temp!(t_29, string);
            string::ctor_0(t_29.p(), c"outerVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer_scope, t_29.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_var,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        929,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"outer_var->slot_index".as_ptr(),
                &0,
                &raw const (*outer_var).slot_index,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        930,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        AssertUses(
            outer_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_36, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"module_scope->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(module_scope, {
                        string::ctor_0(t_36.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_36.live()
                    }),
                );
            }
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        933,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            outer_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_ModuleScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_ModuleScope_Test_test_info_() {
    *HeapSnapshotScopesTest_ModuleScope_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5b92);
            string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ModuleScope".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HeapSnapshotScopesTest(),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    888,
                ),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    888,
                ),
                unique_ptr_5b92::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_ModuleScope_Test>>(
                        TestFactoryImpl::<HeapSnapshotScopesTest_ModuleScope_Test>::internal_new_38b88(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotScopesTest_ModuleScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_CapturedThis_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_CapturedThis_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThis_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThis_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThis_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThis_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThis_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThis_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_CapturedThis_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_CapturedThis_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_CapturedThis_Test_vtable {
        destroy: HeapSnapshotScopesTest_CapturedThis_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_CapturedThis_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_CapturedThis_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_CapturedThis_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_CapturedThis_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let funcs = HeapSnapshotScopesTest::RunJSForObject::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  const first = () => this;\n  const second = () => this;\n  return [first, second];\n}\nouter.call({a: 1});\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let first_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    0,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let second_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    1,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let first_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            first_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"first_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const first_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        955,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let second_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            second_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"second_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const second_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        957,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"first_scope->parent".as_ptr(),
                c"second_scope->parent".as_ptr(),
                &raw const (*first_scope).parent,
                &raw const (*second_scope).parent,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        959,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let outer_scope = (*first_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        961,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let this_var: *const VariableDefinition = {
            rt::temp!(t_13, string);
            string::ctor_0(t_13.p(), c"this".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer_scope, t_13.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"this_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const this_var,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        964,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"this_var->slot_index".as_ptr(),
                &0,
                &raw const (*this_var).slot_index,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        965,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        AssertUses(
            this_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[first_scope, second_scope] as *const [*const SnapshotSourceScopeData; 2]
                    as *const *const SnapshotSourceScopeData,
                __size_: 2,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            first_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            second_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_CapturedThis_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_CapturedThis_Test_test_info_() {
    *HeapSnapshotScopesTest_CapturedThis_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4e9f);
            string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CapturedThis".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HeapSnapshotScopesTest(),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    938,
                ),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    938,
                ),
                unique_ptr_4e9f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_CapturedThis_Test>>(
                        TestFactoryImpl::<HeapSnapshotScopesTest_CapturedThis_Test>::internal_new_1c69a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotScopesTest_CapturedThis_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_CapturedThisMultipleUses_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThisMultipleUses_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThisMultipleUses_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThisMultipleUses_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThisMultipleUses_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_CapturedThisMultipleUses_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotScopesTest_CapturedThisMultipleUses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_vtable {
        destroy: HeapSnapshotScopesTest_CapturedThisMultipleUses_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_CapturedThisMultipleUses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_CapturedThisMultipleUses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_CapturedThisMultipleUses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let arrow_fn = HeapSnapshotScopesTest::RunJSForClosure(
            this as *mut HeapSnapshotScopesTest,
            c"function outer() {\n  return () => [this, this];\n}\nouter.call({a: 1});\n".as_ptr(),
        );
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let arrow_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"arrow_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const arrow_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        982,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let outer_scope = (*arrow_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let this_var: *const VariableDefinition = {
            rt::temp!(t_7, string);
            string::ctor_0(t_7.p(), c"this".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer_scope, t_7.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"this_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const this_var,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        988,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"this_var->slot_index".as_ptr(),
                &0,
                &raw const (*this_var).slot_index,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        989,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // The arrow function is only recorded once here (not both uses).
        AssertUses(
            this_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[arrow_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            arrow_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_test_info_() {
    *HeapSnapshotScopesTest_CapturedThisMultipleUses_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c81);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CapturedThisMultipleUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                972,
            ),
            unique_ptr_6c81::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_CapturedThisMultipleUses_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_CapturedThisMultipleUses_Test>::internal_new_b8028(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_CapturedThisMultipleUses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_EvalScript_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_EvalScript_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_EvalScript_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_EvalScript_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_EvalScript_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_EvalScript_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_EvalScript_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_EvalScript_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_EvalScript_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_EvalScript_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_EvalScript_Test_vtable {
        destroy: HeapSnapshotScopesTest_EvalScript_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_EvalScript_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_EvalScript_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_EvalScript_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_EvalScript_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"eval(\n    'function evalOuter() {\\n' +\n    '  let evalVar = 1;\\n' +\n    '  let unused = 2;\\n' +\n    '  return function evalInner() {\\n' +\n    '    return evalVar;\\n' +\n    '  };\\n' +\n    '}\\n' +\n    'evalOuter();\\n');\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1011,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let outer_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1014,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let eval_scope = (*outer_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_scope,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1017,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"eval_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*eval_scope).scope_id,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1018,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_scope->depth".as_ptr(),
                &0,
                &raw const (*eval_scope).depth,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1019,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*eval_scope).parent,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1020,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let eval_var: *const VariableDefinition = {
            rt::temp!(t_19, string);
            string::ctor_0(t_19.p(), c"evalVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer_scope, t_19.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1023,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_var->slot_index".as_ptr(),
                &0,
                &raw const (*eval_var).slot_index,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1024,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        AssertUses(
            eval_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_26, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer_scope->FindVariable(\"unused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer_scope, {
                        string::ctor_0(t_26.p(), c"unused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_26.live()
                    }),
                );
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1026,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_EvalScript_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_EvalScript_Test_test_info_() {
    *HeapSnapshotScopesTest_EvalScript_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_75f9);
            string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"EvalScript".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HeapSnapshotScopesTest(),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    996,
                ),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    996,
                ),
                unique_ptr_75f9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_EvalScript_Test>>(
                        TestFactoryImpl::<HeapSnapshotScopesTest_EvalScript_Test>::internal_new_6cb60(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotScopesTest_EvalScript_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_vtable {
        destroy: HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  let outerVar = 1;\n  return eval(\n      'let evalVar = 2;\\n' +\n      'function inner() {\\n' +\n      '  return outerVar + evalVar;\\n' +\n      '}\\n' +\n      'inner;\\n');\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1047,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let eval_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1050,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"eval_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*eval_scope).scope_id,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1051,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_scope->depth".as_ptr(),
                &0,
                &raw const (*eval_scope).depth,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1052,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*eval_scope).parent,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1053,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let eval_var: *const VariableDefinition = {
            rt::temp!(t_16, string);
            string::ctor_0(t_16.p(), c"evalVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(eval_scope, t_16.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1056,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_var->slot_index".as_ptr(),
                &0,
                &raw const (*eval_var).slot_index,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1057,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        AssertUses(
            eval_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        let outer_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"outer".as_ptr());
        let outer_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            outer_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1062,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
                return;
            }
        }
        // Since outer calls eval directly, variable emission is disabled for its
        // scope to disable dead context analysis.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"outer_scope->variables.size()".as_ptr(),
                &0,
                &vector_VariableDefinition::size(&raw const (*outer_scope).variables),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1066,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer_scope->FindVariable(\"outerVar\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer_scope, {
                        string::ctor_0(t_29.p(), c"outerVar".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_29.live()
                    }),
                );
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1067,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        // Since eval scripts are parsed self-contained during heap snapshot
        // generation without deserializing the outer ScopeInfo chain, inner only
        // resolves uses of variables declared within the eval script (evalVar).
        // References to outerVar are unresolved / treated as dynamic globals.
        rt::local!(expected_uses, vector_pair_i32_i32);
        vector_pair_i32_i32::__Cr_ctor_T_9a63f(
            expected_uses,
            initializer_list_pair_const_i32_i32 {
                __begin_: &[pair::<i32, i32>::__Cr_new_T_T_141_d5787((*eval_scope).scope_id, (*eval_var).slot_index)]
                    as *const [pair<i32, i32>; 1] as *const pair<i32, i32>,
                __size_: 1,
            },
        );
        let _expected_uses = rt::guard(expected_uses);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_4cf9(
                &raw mut gtest_ar,
                c"inner_scope->uses".as_ptr(),
                c"expected_uses".as_ptr(),
                &raw const (*inner_scope).uses,
                expected_uses,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1076,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            outer_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_test_info_() {
    *HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77d6);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EvalScriptWithEnclosingScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1031,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1031,
            ),
            unique_ptr_77d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test>::internal_new_84edf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_EvalScriptWithEnclosingScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_StrictEvalScript_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_StrictEvalScript_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_StrictEvalScript_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_StrictEvalScript_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_StrictEvalScript_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_StrictEvalScript_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_StrictEvalScript_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_StrictEvalScript_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_StrictEvalScript_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_StrictEvalScript_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_StrictEvalScript_Test_vtable {
        destroy: HeapSnapshotScopesTest_StrictEvalScript_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_StrictEvalScript_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_StrictEvalScript_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_StrictEvalScript_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_StrictEvalScript_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Eval inside a strict function inherits strict mode from the caller.
        // In strict mode eval, 'var' declarations are scoped to the eval scope
        // itself rather than leaking out, and can be allocated to context slots.
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer() {\n  'use strict';\n  return eval(\n      'var evalVar = 1;\\n' +\n      'function inner() {\\n' +\n      '  return evalVar;\\n' +\n      '}\\n' +\n      'inner;\\n');\n}\nouter();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let eval_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-2".as_ptr(),
                c"eval_scope->scope_id".as_ptr(),
                &-2,
                &raw const (*eval_scope).scope_id,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_scope->depth".as_ptr(),
                &0,
                &raw const (*eval_scope).depth,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_scope->parent".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                (*eval_scope).parent,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // In strict eval, 'var evalVar' is a local of the eval scope and allocated
        // to a context slot since 'inner' closes over it.
        let eval_var: *const VariableDefinition = {
            rt::temp!(t_16, string);
            string::ctor_0(t_16.p(), c"evalVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(eval_scope, t_16.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"eval_var->slot_index".as_ptr(),
                &0,
                &raw const (*eval_var).slot_index,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        AssertUses(
            eval_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        let outer_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"outer".as_ptr());
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            outer_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_StrictEvalScript_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_StrictEvalScript_Test_test_info_() {
    *HeapSnapshotScopesTest_StrictEvalScript_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69cc);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StrictEvalScript".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1081,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1081,
            ),
            unique_ptr_69cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_StrictEvalScript_Test>>(
                    TestFactoryImpl::<HeapSnapshotScopesTest_StrictEvalScript_Test>::internal_new_e0005(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_StrictEvalScript_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_vtable {
        destroy: HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that direct eval in an inner scope disables variable emission
        // for both the inner scope and its enclosing outer scopes, while an
        // unaffected sibling function still has its context variables emitted.
        let funcs = HeapSnapshotScopesTest::RunJSForObject::<JSArray>(this as *mut HeapSnapshotScopesTest, c"function enclosing() {\n  let outerVar = 1;\n  function middle() {\n    let middleVar = 2;\n    eval('middleVar');\n  }\n  function sibling() {\n    let siblingVar = 3;\n    return function innerOfSibling() {\n      return siblingVar;\n    };\n  }\n  middle();\n  const inner = sibling();\n  return [enclosing, middle, sibling, inner];\n}\nenclosing();\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let enclosing_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    0,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let middle_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    1,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let sibling_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    2,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let inner_fn =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                JSReceiver::GetElement(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    DirectHandle::<JSReceiver>::new_T_669::<JSArray>(funcs),
                    3,
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        let enclosing_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            enclosing_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"enclosing_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const enclosing_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // Both enclosing and middle contain or have inner scope calling eval,
        // so variable emission must be disabled for both.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"enclosing_scope->variables.size()".as_ptr(),
                &0,
                &vector_VariableDefinition::size(&raw const (*enclosing_scope).variables),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"enclosing_scope->FindVariable(\"outerVar\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(enclosing_scope, {
                        string::ctor_0(t_7.p(), c"outerVar".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_7.live()
                    }),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let middle_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            middle_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"middle_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const middle_scope,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"enclosing_scope".as_ptr(),
                c"middle_scope->parent".as_ptr(),
                &raw const enclosing_scope,
                &raw const (*middle_scope).parent,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"middle_scope->variables.size()".as_ptr(),
                &0,
                &vector_VariableDefinition::size(&raw const (*middle_scope).variables),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"middle_scope->FindVariable(\"middleVar\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(middle_scope, {
                        string::ctor_0(t_20.p(), c"middleVar".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_20.live()
                    }),
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // The sibling function does not call eval and none of its inner scopes
        // call eval, so its context variables must still be emitted.
        let sibling_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            sibling_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sibling_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sibling_scope,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"enclosing_scope".as_ptr(),
                c"sibling_scope->parent".as_ptr(),
                &raw const enclosing_scope,
                &raw const (*sibling_scope).parent,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        let sibling_var: *const VariableDefinition = {
            rt::temp!(t_30, string);
            string::ctor_0(t_30.p(), c"siblingVar".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(sibling_scope, t_30.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sibling_var".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sibling_var,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sibling_var->slot_index".as_ptr(),
                &0,
                &raw const (*sibling_var).slot_index,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"sibling_scope".as_ptr(),
                c"inner_scope->parent".as_ptr(),
                &raw const sibling_scope,
                &raw const (*inner_scope).parent,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        AssertUses(
            sibling_var,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            enclosing_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            middle_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            sibling_fn,
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_test_info_() {
    *HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7524);
        string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DirectEvalDisablesVariableEmission".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HeapSnapshotScopesTest(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1119,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                1119,
            ),
            unique_ptr_7524::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test>,
                >(TestFactoryImpl::<
                    HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test,
                >::internal_new_5df1d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotScopesTest_DirectEvalDisablesVariableEmission_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_WithStatement_Test {
    pub base: HeapSnapshotScopesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotScopesTest_WithStatement_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotScopesTest_WithStatement_Test),
    pub delete: unsafe fn(*mut HeapSnapshotScopesTest_WithStatement_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotScopesTest_WithStatement_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotScopesTest_WithStatement_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotScopesTest_WithStatement_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotScopesTest_WithStatement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotScopesTest_WithStatement_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotScopesTest_WithStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotScopesTest_WithStatement_Test_vtable {
        destroy: HeapSnapshotScopesTest_WithStatement_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotScopesTest_WithStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotScopesTest_WithStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotScopesTest_WithStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotScopesTest::ctor(this as *mut HeapSnapshotScopesTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotScopesTest_WithStatement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let inner_fn = HeapSnapshotScopesTest::RunJSForClosure(this as *mut HeapSnapshotScopesTest, c"function outer(obj) {\n  let outerCaptured = 1;\n  let outerUnused = 2;\n  with (obj) {\n    return function inner() {\n      return outerCaptured;\n    };\n  }\n}\nouter({a: 10});\n".as_ptr());
        HeapSnapshotScopesTest::TakeHeapSnapshot(this as *mut HeapSnapshotScopesTest);
        let inner_scope = HeapSnapshotScopesTest::GetScopeForClosure(
            this as *mut HeapSnapshotScopesTest,
            inner_fn.internal_op_deref_const_6bcd5(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"inner_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const inner_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let with_scope = (*inner_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"with_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const with_scope,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_VariableDefinition::empty(
                    &raw const (*with_scope).variables,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        1211,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"with_scope->variables.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let outer_scope = (*with_scope).parent;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<SnapshotSourceScopeData>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_scope".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_scope,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        let outer_captured: *const VariableDefinition = {
            rt::temp!(t_14, string);
            string::ctor_0(t_14.p(), c"outerCaptured".as_ptr(), rt::zeroed!(allocator<i8>));
            SnapshotSourceScopeData::FindVariable(outer_scope, t_14.live())
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<VariableDefinition>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_captured".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_captured,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"outer_captured->slot_index".as_ptr(),
                &0,
                &raw const (*outer_captured).slot_index,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_21, string);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<VariableDefinition>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"outer_scope->FindVariable(\"outerUnused\")".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    SnapshotSourceScopeData::FindVariable(outer_scope, {
                        string::ctor_0(t_21.p(), c"outerUnused".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_21.live()
                    }),
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                        1220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // The potential use of outerCaptured should be reported.
        AssertUses(
            outer_captured,
            initializer_list::<*const SnapshotSourceScopeData> {
                __begin_: &[inner_scope] as *const [*const SnapshotSourceScopeData; 1]
                    as *const *const SnapshotSourceScopeData,
                __size_: 1,
            },
        );
        HeapSnapshotScopesTest::CheckContextSlots_DirectHandle_JSFunction(
            this as *mut HeapSnapshotScopesTest,
            inner_fn,
        );
    }
}

pub static HeapSnapshotScopesTest_WithStatement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotScopesTest_WithStatement_Test_test_info_() {
    *HeapSnapshotScopesTest_WithStatement_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5a07);
            string::ctor_0(t_1.p(), c"HeapSnapshotScopesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WithStatement".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HeapSnapshotScopesTest(),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    1191,
                ),
                SuiteApiResolver::<HeapSnapshotScopesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".as_ptr(),
                    1191,
                ),
                unique_ptr_5a07::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotScopesTest_WithStatement_Test>>(
                        TestFactoryImpl::<HeapSnapshotScopesTest_WithStatement_Test>::internal_new_36d07(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotScopesTest_WithStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotScopesTest::dtor(this as *mut HeapSnapshotScopesTest); }
}
