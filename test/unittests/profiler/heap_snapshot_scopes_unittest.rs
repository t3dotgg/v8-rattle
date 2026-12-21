// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-scopes-unittest.cc

use std::ptr;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_data::FixedArray;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_profiler::HeapSnapshotOptions;
use crate::include::v8_script::{Module, NoCacheReason, ScriptCompiler, ScriptCompilerSource};
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::initializer_list::initializer_list;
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
use crate::lib::string::{eq, string};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32PairI32, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_2, check_not_null};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_native_context_heap_object;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapGraphEdgeType, HeapSnapshot};
use crate::test_::unittests::copies::lib::iterator::size_snapshot_source_scope_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_heap_snapshot_scopes_test;
use crate::test_::unittests::profiler::heap_snapshot_utils::{get_entry_for_heap_object, get_int_edge, get_named_edge};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapSnapshotSourceScopeData,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorSnapshotScopeId, ne_2, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    AbslHashValueWithIdx, Hash, HashStateBase, MixingHashState,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_ne, expect_eq,
    expect_eq_2, expect_eq_6, expect_lt_3, expect_ne, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonI8, FormatForComparisonStr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn absl_hash_value(h: MixingHashState, s: Ptr<SnapshotScopeId>) -> MixingHashState {
    HashStateBase::combine_with_value_i32_i32(h, s.script_node_index.p(), s.scope_id.p())
}

rt::forward!(MixingHashState as AbslHashValueWithIdx<SnapshotScopeId>: absl_hash_value(h: Self, s: Ptr<SnapshotScopeId>) -> Self = absl_hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDefinition {
    pub name: string,
    pub slot_index: i32,
    pub declaring_scope: SnapshotScopeId,
    pub uses: vector<SnapshotScopeId, allocator<SnapshotScopeId>>,
}

impl VariableDefinition {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: string::new_move(other.name.p()),
            slot_index: other.slot_index,
            declaring_scope: other.declaring_scope,
            uses: vector::new_move(other.uses.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.uses.destroy();
        self.name.destroy();
    }
}

rt::forward!(VariableDefinition as NewWithZone<Ptr<VariableDefinition>, false, (), (), (), false>: new(other: Ptr<VariableDefinition>) -> Self = Self::new_move);

impl rt::Destroy for VariableDefinition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDefinition) { VariableDefinition::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotSourceScopeData {
    pub script_entry: Ptr<HeapEntry>,
    pub script_node_index: i32,
    pub scope_id: i32,
    pub depth: i32,
    pub id: SnapshotScopeId,
    pub parent: Ptr<SnapshotSourceScopeData>,
    pub children: vector<Ptr<SnapshotSourceScopeData>, allocator<Ptr<SnapshotSourceScopeData>>>,
    /// (declaring_scope_id, slot_index)
    pub uses: VectorI32PairI32,
    pub variables: vector<VariableDefinition, allocator<VariableDefinition>>,
}

impl SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.variables.destroy_2();
        self.uses.destroy();
        self.children.destroy();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_entry: Ptr::null(),
            script_node_index: -1,
            scope_id: -1,
            depth: 0,
            id: SnapshotScopeId::new(),
            parent: Ptr::null(),
            children: vector::new(),
            uses: VectorI32PairI32::new(),
            variables: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            script_entry: other.script_entry,
            script_node_index: other.script_node_index,
            scope_id: other.scope_id,
            depth: other.depth,
            id: other.id,
            parent: other.parent,
            children: vector::new_move(other.children.p()),
            uses: VectorI32PairI32::new_move(other.uses.p()),
            variables: vector::new_move(other.variables.p()),
        }
    }

    #[inline]
    pub unsafe fn find_variable(&self, name: Ptr<string>) -> Ptr<VariableDefinition> {
        for var in rt::each(self.variables.begin().__i, self.variables.end().__i) {
            if eq(var.name.p(), name) {
                return var;
            }
        }
        Ptr::null()
    }
}

impl rt::Destroy for SnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotSourceScopeData) { SnapshotSourceScopeData::destroy(&*this) }
}

rt::forward!(SnapshotSourceScopeData as NewWithZone<Ptr<SnapshotSourceScopeData>, false, (), (), (), false>: new(other: Ptr<SnapshotSourceScopeData>) -> Self = Self::new_move);

pub unsafe fn assert_uses(
    var: Ptr<VariableDefinition>,
    expected_scopes: initializer_list<Ptr<SnapshotSourceScopeData>>,
) {
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        var.p(),
        VariableDefinition,
        c"var",
        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
        76
    );
    rt::scoped!(vector<SnapshotScopeId, allocator<SnapshotScopeId>>, expected_ids = vector::<SnapshotScopeId, allocator<SnapshotScopeId>>::new());
    expected_ids.reserve(size_snapshot_source_scope_data(expected_scopes));
    for scope in rt::values(expected_scopes.begin(), expected_scopes.end()) {
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            scope.p(),
            SnapshotSourceScopeData,
            c"scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            80
        );
        expected_ids.push_back_copy(scope.id);
    }
    rt::scoped!(vector<SnapshotScopeId, allocator<SnapshotScopeId>>, actual_ids = vector::new_copy(var.uses.p()));
    sort::<_, Ptr<SnapshotScopeId>, _, __unwrap_iter_impl<__wrap_iter<Ptr<SnapshotScopeId>>>>(
        expected_ids.begin_mut(),
        expected_ids.end_mut(),
    );
    sort::<_, Ptr<SnapshotScopeId>, _, __unwrap_iter_impl<__wrap_iter<Ptr<SnapshotScopeId>>>>(
        actual_ids.begin_mut(),
        actual_ids.end_mut(),
    );
    expect_eq_2!(actual_ids.p(), expected_ids.p(), vector<SnapshotScopeId, allocator<SnapshotScopeId>>, vector<SnapshotScopeId, allocator<SnapshotScopeId>>, c"actual_ids", c"expected_ids", c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc", 86);
}

pub unsafe fn link_scopes_and_variables(
    scopes: Ptr<vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>>,
) {
    rt::scoped!(FlatHashMapSnapshotSourceScopeData, scope_lookup = FlatHashMapSnapshotSourceScopeData::new());
    for scope in rt::each(scopes.begin_mut().__i, scopes.end_mut().__i) {
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>>::index_flat_hash_map_policy::<SnapshotScopeId, Ptr<SnapshotSourceScopeData>, SnapshotScopeId, RawHashSetIteratorSnapshotScopeId>(&scope_lookup, scope.id.p()).m() = scope;
    }
    rt::scoped!(
        vector<Ptr<SnapshotSourceScopeData>, allocator<Ptr<SnapshotSourceScopeData>>>,
        ancestor_stack = vector::<Ptr<SnapshotSourceScopeData>, allocator<Ptr<SnapshotSourceScopeData>>>::new()
    );
    for scope in rt::each(scopes.begin_mut().__i, scopes.end_mut().__i) {
        while ancestor_stack.size() > scope.depth as usize {
            ancestor_stack.pop_back();
        }
        if !ancestor_stack.empty() && (*ancestor_stack.back_mut()).script_node_index != scope.script_node_index {
            ancestor_stack.clear();
        }
        if !ancestor_stack.empty() {
            scope.m().parent = *ancestor_stack.back_mut();
            (*ancestor_stack.back_mut()).children.push_back_move(scope);
        }
        ancestor_stack.push_back_move(scope);
        for use_ in rt::each(scope.uses.begin_mut().__i, scope.uses.end_mut().__i) {
            let decl_id = SnapshotScopeId { script_node_index: scope.script_node_index, scope_id: use_.first };
            let slot_idx = use_.second;
            let it = raw_hash_set_2::<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>::find_mut::<
                SnapshotScopeId,
                map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
                Hash<SnapshotScopeId>,
            >(&scope_lookup, decl_id.p());
            if ne_2(
                it.p(),
                Ptr::to(
                    &mut raw_hash_set_2::<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>::end_mut::<
                        map_slot_type<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>,
                    >(&scope_lookup),
                ),
            ) && slot_idx >= 0
                && (slot_idx as usize) < it.arrow().second.variables.size()
            {
                it.arrow().second.variables.index_mut(slot_idx as usize).uses.push_back_copy(scope.id);
            }
        }
    }
}

pub unsafe fn extract_source_scopes(
    ret: Ptr<vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>>,
    snapshot: Ptr<HeapSnapshot>,
) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    let scopes = snapshot.source_scopes();
    let context_vars = snapshot.source_scope_context_vars();
    let uses = snapshot.source_scope_uses();
    ret.reserve_2(scopes.size());
    let mut cv_offset: usize = 0;
    let mut uses_offset: usize = 0;
    for scope in rt::each(scopes.begin().__i, scopes.end().__i) {
        rt::scoped!(SnapshotSourceScopeData, data = SnapshotSourceScopeData::new());
        data.script_entry = scope.script_entry;
        data.script_node_index = if !scope.script_entry.is_null() { scope.script_entry.index() } else { -1 };
        data.scope_id = scope.scope_id;
        data.depth = scope.depth;
        data.id = SnapshotScopeId { script_node_index: data.script_node_index, scope_id: data.scope_id };
        data.variables.reserve_2(scope.scope_context_vars_count as usize);
        let mut c: u32 = 0;
        while c < scope.scope_context_vars_count {
            data.variables.push_back_move_2(Ptr::to(
                &mut rt::scoped(VariableDefinition {
                    name: string::with_value(
                        *context_vars.index(cv_offset.wrapping_add(c as usize)),
                        rt::zeroed!(allocator<i8>),
                    ),
                    slot_index: c as i32,
                    declaring_scope: data.id,
                    uses: vector::new(),
                })
                .0,
            ));
            c += 1;
        }
        cv_offset = cv_offset.wrapping_add(scope.scope_context_vars_count as usize);
        let mut u: u32 = 0;
        while u < scope.scope_uses_count {
            let use_ = uses.index(uses_offset.wrapping_add(u as usize));
            data.uses.push_back_move(pair::with_t1(use_.declaring_scope_id, use_.slot_index));
            u += 1;
        }
        uses_offset = uses_offset.wrapping_add(scope.scope_uses_count as usize);
        ret.push_back_move_2(data.p());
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
    pub base: TestWithContext,
    pub snapshot: Ptr<HeapSnapshot>,
    pub scopes: vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>,
}

rt::derives!(HeapSnapshotScopesTest, base: TestWithContext);

impl HeapSnapshotScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_VTABLE));
        self.m().snapshot = Ptr::null();
        self.m().scopes = vector::<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_VTABLE));
        self.scopes.destroy_2();
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self);
    }

    #[inline]
    pub unsafe fn take_heap_snapshot(&self) {
        let heap_profiler = TestWithIsolate::i_isolate(self).heap_mut().heap_profiler();
        let options = HeapSnapshotOptions::new();
        self.m().snapshot = heap_profiler.take_snapshot(options);
        rt::object!(vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>, t = extract_source_scopes(self.snapshot));
        self.scopes.assign_move_move(t);
    }

    #[inline]
    pub unsafe fn run_js_for_object<T: Copy>(&self, source: Ptr<i8>) -> DirectHandle<T> {
        let val = self.run_js(source);
        DirectHandle::from_handle(cast::<T, Object, _, Handle_2<T>>(Utils::open_handle_data(val.deref().cast())))
    }

    #[inline]
    pub unsafe fn run_js_for_closure(&self, source: Ptr<i8>) -> DirectHandle<JSFunction> {
        self.run_js_for_object::<JSFunction>(source)
    }

    #[inline]
    pub unsafe fn resolve_module_callback(
        context: Local<Context>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        MaybeLocal::new()
    }

    pub unsafe fn resolve_module_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::resolve_module_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn run_module(&self, source: Ptr<i8>) -> Local<Module> {
        let source_string =
            Ptr::to(&mut String::new_from_utf8(TestWithIsolate::isolate(self), source, NewStringType::Normal, -1))
                .to_local_checked();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(
                        TestWithIsolate::isolate(self),
                        c"module.js".p(),
                        NewStringType::Normal,
                        -1
                    ))
                    .to_local_checked()
                ),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(source_string, origin, Ptr::null(), Ptr::null())
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(
            Ptr::to(&mut module.instantiate_module_2(self.context(), Some(Self::resolve_module_callback_plain), None))
                .from_just_move(),
            c"module->InstantiateModule(context(), ResolveModuleCallback).FromJust()"
        );
        let promise = module.evaluate(self.context());
        check!(!promise.is_empty(), c"!promise.IsEmpty()");
        check_eq_2!(
            promise.to_local_checked().state(),
            c"promise.ToLocalChecked()->State() == v8::Promise::kFulfilled"
        );
        module
    }

    #[inline]
    pub unsafe fn get_module_export(&self, module: Local<Module>, export_name: Ptr<i8>) -> DirectHandle<JSFunction> {
        let ns = module.get_module_namespace(ModuleImportPhase::Evaluation).as_();
        let export_val = Ptr::to(
            &mut ns.get(
                self.context(),
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(
                        TestWithIsolate::isolate(self),
                        export_name,
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked(),
                ),
            ),
        )
        .to_local_checked();
        DirectHandle::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(Utils::open_handle_data(
            export_val.deref().cast(),
        )))
    }

    #[inline]
    pub unsafe fn get_scope_id(&self, function: Tagged<JSFunction>) -> SnapshotScopeId {
        let entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), self.snapshot, function.base);
        check_not_null!(entry, c"(entry) != nullptr");
        self.get_scope_id_heap_entry(entry)
    }

    #[inline]
    pub unsafe fn get_scope_for_closure(&self, function: Tagged<JSFunction>) -> Ptr<SnapshotSourceScopeData> {
        check_not_null!(self.snapshot, c"(snapshot_) != nullptr");
        let scope_id = self.get_scope_id(function);
        let scope = self.find_scope_by_id(scope_id);
        check_not_null!(scope, c"(scope) != nullptr");
        scope
    }

    #[inline]
    pub unsafe fn find_scope_with_context_var_in_script(
        &self,
        scope_in_script: Ptr<SnapshotSourceScopeData>,
        var_name: Ptr<string>,
    ) -> Ptr<SnapshotSourceScopeData> {
        check_not_null!(scope_in_script, c"(scope_in_script) != nullptr");
        let script_entry = scope_in_script.script_entry;
        check_not_null!(script_entry, c"(script_entry) != nullptr");
        for scope in rt::each(self.scopes.begin().__i, self.scopes.end().__i) {
            if scope.script_entry == script_entry && !scope.find_variable(var_name).is_null() {
                return scope;
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn check_context_slots(&self, function: DirectHandle<JSFunction>) {
        self.check_context_slots_tagged(function.deref());
    }

    #[inline]
    pub unsafe fn check_context_slots_tagged(&self, function: Tagged<JSFunction>) {
        check_not_null!(self.snapshot, c"(snapshot_) != nullptr");
        let func_scope = self.get_scope_for_closure(function);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            func_scope.p(),
            SnapshotSourceScopeData,
            c"func_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            271
        );
        let mut curr_scope = func_scope.parent;
        let mut ctx = function.context();
        while !ctx.base.is_null() && !is_native_context_heap_object(ctx.base) {
            {
                let scope_info = ctx.scope_info();
                let ctx_scope_id = scope_info.unique_id_in_script();
                while !curr_scope.is_null() && curr_scope.scope_id != ctx_scope_id {
                    expect_true!(
                        curr_scope.variables.empty(),
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                        c"curr_scope->variables.empty()",
                        281
                    );
                    curr_scope = curr_scope.parent;
                }
                assert_ne!(
                    Ptr::to(&mut Ptr::null()),
                    curr_scope.p(),
                    SnapshotSourceScopeData,
                    c"curr_scope",
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                    284
                );
                expect_eq!(
                    curr_scope.scope_id.p(),
                    ctx_scope_id.p(),
                    i32,
                    i32,
                    c"curr_scope->scope_id",
                    c"ctx_scope_id",
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                    285
                );
                if curr_scope.variables.empty() {
                    // Context variable emission was disabled for this scope (e.g., script
                    // scope, class scope, or a scope containing/enclosing direct eval).
                } else {
                    let local_count = scope_info.context_local_count();
                    expect_eq!(
                        Ptr::to(&mut curr_scope.variables.size()),
                        Ptr::to(&mut (local_count as usize)),
                        usize,
                        usize,
                        c"curr_scope->variables.size()",
                        c"static_cast<size_t>(local_count)",
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                        293
                    );
                    // Check that the variables from the source scopes match exactly the
                    // order of context fields in the corresponding ScopeInfo.
                    let mut i: i32 = 0;
                    while i < local_count {
                        {
                            let var_def = curr_scope.variables.index(i as usize);
                            expect_eq!(
                                var_def.slot_index.p(),
                                i.p(),
                                i32,
                                i32,
                                c"var_def.slot_index",
                                c"i",
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                                299
                            );
                            {
                                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, Ptr<i8>, FormatForComparisonI8>(c"var_def.name".p(), c"scope_info->ContextInlinedLocalName(i)->ToCString().get()".p(), var_def.name.p(), Ptr::to(&mut rt::scoped(scope_info.context_inlined_local_name(i).to_c_string(Ptr::null())).0.get())));
                                if !gtest_ar.to_bool() {
                                    rt::object!(t = Message::construct());
                                    rt::object!(
                                        t_2 = AssertHelper::construct(
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                                            301,
                                            gtest_ar.failure_message()
                                        )
                                    );
                                    t_2.assign(t);
                                }
                            }
                            let slot_index = scope_info.context_header_length().wrapping_add(i);
                            expect_lt_3!(
                                slot_index.p(),
                                Ptr::to(&mut ctx.length()),
                                c"slot_index",
                                c"ctx->length()",
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                                304
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                }
                let ctx_entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), self.snapshot, ctx.base);
                assert_ne!(
                    Ptr::to(&mut Ptr::null()),
                    ctx_entry.p(),
                    HeapEntry,
                    c"ctx_entry",
                    c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                    309
                );
                rt::scoped!(
                    vector<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>,
                    context_var_edges = vector::<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>::new()
                );
                let mut i: i32 = 0;
                while i < ctx_entry.children_count() {
                    let edge = ctx_entry.child(i);
                    if matches!(edge.type_(), HeapGraphEdgeType::ContextVariable) {
                        context_var_edges.push_back_copy(edge);
                    }
                    i += 1;
                }
                if !curr_scope.variables.empty() {
                    assert_eq!(
                        Ptr::to(&mut curr_scope.variables.size()),
                        Ptr::to(&mut context_var_edges.size()),
                        usize,
                        usize,
                        c"curr_scope->variables.size()",
                        c"context_var_edges.size()",
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                        318
                    );
                    let mut i: usize = 0;
                    while i < context_var_edges.size() {
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, Ptr<i8>, FormatForComparisonStr>(c"curr_scope->variables[i].name".p(), c"context_var_edges[i]->name()".p(), curr_scope.variables.index(i).name.p(), Ptr::to(&mut (*context_var_edges.index_mut(i)).name())));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                                        321,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        i += 1;
                    }
                }
                if !is_native_context_heap_object(ctx.previous().base) {
                    let prev_edge = get_named_edge(ctx_entry, c"previous".p());
                    assert_ne!(
                        Ptr::to(&mut Ptr::null()),
                        prev_edge.p(),
                        HeapGraphEdge,
                        c"prev_edge",
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                        326
                    );
                    let prev_entry =
                        get_entry_for_heap_object(TestWithIsolate::i_isolate(self), self.snapshot, ctx.previous().base);
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"prev_entry".p(), c"prev_edge->to()".p(), prev_entry.p(), Ptr::to(&mut prev_edge.to())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                                329,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                curr_scope = curr_scope.parent;
            }
            ctx = ctx.previous();
        }
        while !curr_scope.is_null() {
            expect_true!(
                curr_scope.variables.empty(),
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
                c"curr_scope->variables.empty()",
                336
            );
            curr_scope = curr_scope.parent;
        }
    }

    #[inline]
    pub unsafe fn find_scope_by_id(&self, id: SnapshotScopeId) -> Ptr<SnapshotSourceScopeData> {
        for scope in rt::each(self.scopes.begin().__i, self.scopes.end().__i) {
            if scope.id.eq(id) {
                return scope;
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn get_scope_id_heap_entry(&self, function_entry: Ptr<HeapEntry>) -> SnapshotScopeId {
        let shared_edge = get_named_edge(function_entry, c"shared".p());
        let shared_entry: Ptr<HeapEntry> = if !shared_edge.is_null() { shared_edge.to() } else { function_entry };
        let script_edge = get_named_edge(shared_entry, c"script".p());
        check_not_null!(script_edge, c"(script_edge) != nullptr");
        let script_entry = script_edge.to();
        let scope_id = get_int_edge(shared_entry, c"scope_id".p());
        check!(scope_id.has_value(), c"scope_id.has_value()");
        SnapshotScopeId { script_node_index: script_entry.index(), scope_id: *scope_id.deref_mut() }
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
        type_info: ptr::null(),
        slots: HeapSnapshotScopesTestVtable {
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
pub struct HeapSnapshotScopesTestBasicTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestBasicTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestBasicTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function outer(a) {\n  let b = 1;\n  b = 2;\n  {\n    let blockScoped = 3;\n    b = blockScoped;\n  }\n  function inner(c) {\n    let d = 2;\n    return a + b + c + d;\n  }\n  return inner;\n}\nouter(10);\n".p());
        self.take_heap_snapshot();
        let inner = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner.script_entry.p(),
            HeapEntry,
            c"inner->script_entry",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            392
        );
        let outer = inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            395
        );
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut outer.children.size()),
            u32,
            usize,
            c"2u",
            c"outer->children.size()",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            396
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"inner".p(), c"outer->children[0]".p(), inner.p(), outer.children.index(0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        397,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let block_scope = *outer.children.index(1);
        let var_a =
            outer.find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"a".p(), rt::zeroed!(allocator<i8>))).0));
        let var_b =
            outer.find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"b".p(), rt::zeroed!(allocator<i8>))).0));
        assert_uses(var_a, initializer_list::of(&[inner]));
        // Currently all uses of a context variable are added. Even if its within the
        // defining function.
        assert_uses(var_b, initializer_list::of(&[outer, block_scope, inner]));
        self.check_context_slots(inner_fn);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Basic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    373,
                ))
                .0,
            ),
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                373,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                373,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestBasicTest>(
                    TestFactoryImpl::<HeapSnapshotScopesTestBasicTest>::new_heap_snapshot_scopes_test_basic_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapSnapshotScopesTestBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestBasicTestVtable {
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
pub struct HeapSnapshotScopesTestClosesOverVariableTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestClosesOverVariableTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestClosesOverVariableTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function outer() {\n  let captured = 1;\n  let blockCaptured = 2;\n  let stackOnly = 3;\n  return function inner() {\n    {\n      let blockScoped = 4;\n      blockCaptured += blockScoped;\n    }\n    return captured;\n  };\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut inner_scope.children.size()),
            u32,
            usize,
            c"1u",
            c"inner_scope->children.size()",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            428
        );
        let block_scope = *inner_scope.children.index(0);
        let outer = inner_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            432
        );
        let captured = outer
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"captured".p(), rt::zeroed!(allocator<i8>))).0));
        expect_eq!(
            Ptr::to(&mut 0),
            captured.slot_index.p(),
            i32,
            i32,
            c"0",
            c"captured->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            434
        );
        assert_uses(captured, initializer_list::of(&[inner_scope]));
        let block_captured = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"blockCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        expect_eq!(
            Ptr::to(&mut 1),
            block_captured.slot_index.p(),
            i32,
            i32,
            c"1",
            c"block_captured->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            439
        );
        assert_uses(block_captured, initializer_list::of(&[block_scope]));
        expect_eq_6!(
            Ptr::null(),
            outer.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"stackOnly".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer->FindVariable(\"stackOnly\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            442
        );
        expect_eq_6!(
            Ptr::null(),
            block_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"blockScoped".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"block_scope->FindVariable(\"blockScoped\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            443
        );
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_closes_over_variable_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClosesOverVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 409)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 409), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 409), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestClosesOverVariableTest>(TestFactoryImpl::<HeapSnapshotScopesTestClosesOverVariableTest>::new_heap_snapshot_scopes_test_closes_over_variable_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestClosesOverVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CLOSES_OVER_VARIABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestClosesOverVariableTestVtable {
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
pub struct HeapSnapshotScopesTestUsesInDifferentClosuresTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestUsesInDifferentClosuresTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestUsesInDifferentClosuresTest {
    pub unsafe fn test_body(&self) {
        let funcs = self.run_js_for_object::<JSArray>(c"function outer() {\n  let captured = 1;\n  function first() {\n    return captured + captured;\n  }\n  const second = () => captured;\n  return [first, second];\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let first_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                0,
            )
            .to_handle_checked_2(),
        ));
        let second_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                1,
            )
            .to_handle_checked_2(),
        ));
        let first = self.get_scope_for_closure(first_fn.deref());
        let second = self.get_scope_for_closure(second_fn.deref());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"first->parent".p(), c"second->parent".p(), first.parent.p(), second.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        468,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let outer = first.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            470
        );
        let captured = outer
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"captured".p(), rt::zeroed!(allocator<i8>))).0));
        assert_uses(captured, initializer_list::of(&[first, first, second]));
        self.check_context_slots(first_fn);
        self.check_context_slots(second_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_uses_in_different_closures_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"UsesInDifferentClosures".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 447)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 447), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 447), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestUsesInDifferentClosuresTest>(TestFactoryImpl::<HeapSnapshotScopesTestUsesInDifferentClosuresTest>::new_heap_snapshot_scopes_test_uses_in_different_closures_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestUsesInDifferentClosuresTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_USES_IN_DIFFERENT_CLOSURES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestUsesInDifferentClosuresTestVtable {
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
pub struct HeapSnapshotScopesTestFreeVariablesTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestFreeVariablesTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestFreeVariablesTest {
    pub unsafe fn test_body(&self) {
        let arrow =
            self.run_js_for_closure(c"function outer() {\n  return () => missing + missing;\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let arrow_scope = self.get_scope_for_closure(arrow.deref());
        expect_true!(
            arrow_scope.variables.empty(),
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            c"arrow_scope->variables.empty()",
            487
        );
        expect_true!(
            arrow_scope.uses.empty(),
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            c"arrow_scope->uses.empty()",
            488
        );
        // Free variable `missing` should not be allocated as a context variable in
        // outer or the arrow function.
        expect_eq_6!(
            Ptr::null(),
            self.find_scope_with_context_var_in_script(
                arrow_scope,
                Ptr::to(&mut rt::scoped(string::with_value(c"missing".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            SnapshotSourceScopeData,
            c"FindScopeWithContextVarInScript(arrow_scope, \"missing\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            492
        );
        self.check_context_slots(arrow);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_free_variables_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 478)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 478), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 478), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestFreeVariablesTest>(TestFactoryImpl::<HeapSnapshotScopesTestFreeVariablesTest>::new_heap_snapshot_scopes_test_free_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestFreeVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_FREE_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestFreeVariablesTestVtable {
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
pub struct HeapSnapshotScopesTestGlobalVariablesTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestGlobalVariablesTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestGlobalVariablesTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"let scriptLet = 1;\nconst scriptConst = 2;\nvar scriptVar = 3;\nfunction inner() {\n  return scriptLet + scriptConst + scriptVar;\n}\ninner;\n".p());
        self.take_heap_snapshot();
        let inner = self.get_scope_for_closure(inner_fn.deref());
        // Script scope contains global lexical variables (let and const) that can be
        // accessed across different scripts, for which uses are not tracked.
        // Therefore, context variables are omitted for script scopes to disable dead
        // context analysis.
        let script_scope = inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            script_scope.p(),
            SnapshotSourceScopeData,
            c"script_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            514
        );
        expect_eq!(
            Ptr::to(&mut 0),
            script_scope.depth.p(),
            i32,
            i32,
            c"0",
            c"script_scope->depth",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            515
        );
        expect_eq_6!(
            Ptr::null(),
            script_scope.parent,
            SnapshotSourceScopeData,
            c"script_scope->parent",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            516
        );
        expect_true!(
            script_scope.variables.empty(),
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            c"script_scope->variables.empty()",
            517
        );
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_global_variables_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"GlobalVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 496)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 496), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 496), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestGlobalVariablesTest>(TestFactoryImpl::<HeapSnapshotScopesTestGlobalVariablesTest>::new_heap_snapshot_scopes_test_global_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestGlobalVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_GLOBAL_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestGlobalVariablesTestVtable {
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
pub struct HeapSnapshotScopesTestFunctionVarCapturedTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestFunctionVarCapturedTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestFunctionVarCapturedTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function outer() {\n  var varCaptured = 1;\n  let letCaptured = 2;\n  const constCaptured = 3;\n  var varUnused = 4;\n  return function inner() {\n    return varCaptured + letCaptured + constCaptured;\n  };\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let inner = self.get_scope_for_closure(inner_fn.deref());
        let outer = inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            538
        );
        let var = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"varCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let let_var = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"letCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let const_var = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"constCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        expect_eq_6!(
            Ptr::null(),
            outer.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"varUnused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer->FindVariable(\"varUnused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            542
        );
        assert_uses(var, initializer_list::of(&[inner]));
        assert_uses(let_var, initializer_list::of(&[inner]));
        assert_uses(const_var, initializer_list::of(&[inner]));
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_function_var_captured_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"FunctionVarCaptured".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 521)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 521), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 521), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestFunctionVarCapturedTest>(TestFactoryImpl::<HeapSnapshotScopesTestFunctionVarCapturedTest>::new_heap_snapshot_scopes_test_function_var_captured_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestFunctionVarCapturedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_FUNCTION_VAR_CAPTURED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestFunctionVarCapturedTestVtable {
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
pub struct HeapSnapshotScopesTestForOfBodyScopeTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestForOfBodyScopeTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestForOfBodyScopeTest {
    pub unsafe fn test_body(&self) {
        let closures = self.run_js_for_object::<JSArray>(c"function makeClosures() {\n  const closures = [];\n  for (const item of [1, 2]) {\n    const captured = {item};\n    const unused = 42;\n    closures.push(function blockInner() {\n      return captured;\n    });\n  }\n  return closures;\n}\nmakeClosures();\n".p());
        self.take_heap_snapshot();
        let block_inner_fn =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
                JSReceiver::get_element(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_direct_handle_js_array(closures),
                    0,
                )
                .to_handle_checked_2(),
            ));
        let block_inner = self.get_scope_for_closure(block_inner_fn.deref());
        let body_scope = block_inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            body_scope.p(),
            SnapshotSourceScopeData,
            c"body_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            572
        );
        let captured = body_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"captured".p(), rt::zeroed!(allocator<i8>))).0));
        assert_uses(captured, initializer_list::of(&[block_inner]));
        expect_eq_6!(
            Ptr::null(),
            body_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"body_scope->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            575
        );
        // `item` is only used locally to initialize `captured` and is not closed
        // over, so it should not be context-allocated.
        let loop_scope = body_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            loop_scope.p(),
            SnapshotSourceScopeData,
            c"loop_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            580
        );
        expect_eq_6!(
            Ptr::null(),
            loop_scope
                .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"item".p(), rt::zeroed!(allocator<i8>))).0)),
            VariableDefinition,
            c"loop_scope->FindVariable(\"item\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            581
        );
        expect_eq_6!(
            Ptr::null(),
            self.find_scope_with_context_var_in_script(
                body_scope,
                Ptr::to(&mut rt::scoped(string::with_value(c"item".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            SnapshotSourceScopeData,
            c"FindScopeWithContextVarInScript(body_scope, \"item\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            582
        );
        self.check_context_slots(block_inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_for_of_body_scope_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForOfBodyScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 550)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 550), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 550), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestForOfBodyScopeTest>(TestFactoryImpl::<HeapSnapshotScopesTestForOfBodyScopeTest>::new_heap_snapshot_scopes_test_for_of_body_scope_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestForOfBodyScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_BODY_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestForOfBodyScopeTestVtable {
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
pub struct HeapSnapshotScopesTestForOfIterationVariableTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestForOfIterationVariableTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestForOfIterationVariableTest {
    pub unsafe fn test_body(&self) {
        let closures = self.run_js_for_object::<JSArray>(c"function makeClosures(values) {\n  const closures = [];\n  for (const item of values) {\n    closures.push(() => item);\n  }\n  return closures;\n}\nmakeClosures([1, 2]);\n".p());
        self.take_heap_snapshot();
        let arrow_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(closures),
                0,
            )
            .to_handle_checked_2(),
        ));
        let arrow = self.get_scope_for_closure(arrow_fn.deref());
        let loop_scope = arrow.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            loop_scope.p(),
            SnapshotSourceScopeData,
            c"loop_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            603
        );
        let item_var = loop_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"item".p(), rt::zeroed!(allocator<i8>))).0));
        assert_uses(item_var, initializer_list::of(&[arrow]));
        self.check_context_slots(arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_for_of_iteration_variable_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForOfIterationVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 586)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 586), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 586), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestForOfIterationVariableTest>(TestFactoryImpl::<HeapSnapshotScopesTestForOfIterationVariableTest>::new_heap_snapshot_scopes_test_for_of_iteration_variable_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestForOfIterationVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_FOR_OF_ITERATION_VARIABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestForOfIterationVariableTestVtable {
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
pub struct HeapSnapshotScopesTestClassicForLoopTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestClassicForLoopTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestClassicForLoopTest {
    pub unsafe fn test_body(&self) {
        let callbacks = self.run_js_for_object::<JSArray>(c"function makeCallbacks() {\n  const callbacks = [];\n  for (let index = 0; index < 2; ++index) {\n    callbacks.push(() => index);\n  }\n  return callbacks;\n}\nmakeCallbacks();\n".p());
        self.take_heap_snapshot();
        let arrow_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(callbacks),
                0,
            )
            .to_handle_checked_2(),
        ));
        let arrow = self.get_scope_for_closure(arrow_fn.deref());
        let loop_body_scope = arrow.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            loop_body_scope.p(),
            SnapshotSourceScopeData,
            c"loop_body_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            626
        );
        let index_var = loop_body_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"index".p(), rt::zeroed!(allocator<i8>))).0));
        // The iteration scope itself uses index (in condition/update), and the
        // inner arrow closure also uses index.
        assert_uses(index_var, initializer_list::of(&[loop_body_scope, loop_body_scope, arrow]));
        self.check_context_slots(arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_classic_for_loop_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClassicForLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 609)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 609), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 609), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestClassicForLoopTest>(TestFactoryImpl::<HeapSnapshotScopesTestClassicForLoopTest>::new_heap_snapshot_scopes_test_classic_for_loop_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestClassicForLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CLASSIC_FOR_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestClassicForLoopTestVtable {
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
pub struct HeapSnapshotScopesTestCatchTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestCatchTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestCatchTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function makeHandler() {\n  try {\n    throw new Error('boom');\n  } catch (error) {\n    const detail = error.message;\n    const unused = 42;\n    return function inner() {\n      return [error, detail];\n    };\n  }\n}\nmakeHandler();\n".p());
        self.take_heap_snapshot();
        let inner = self.get_scope_for_closure(inner_fn.deref());
        let catch_block = inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            catch_block.p(),
            SnapshotSourceScopeData,
            c"catch_block",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            654
        );
        let catch_scope = catch_block.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            catch_scope.p(),
            SnapshotSourceScopeData,
            c"catch_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            657
        );
        expect_eq_6!(
            Ptr::null(),
            catch_block.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"catch_block->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            659
        );
        let error_var = catch_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"error".p(), rt::zeroed!(allocator<i8>))).0));
        let detail_var = catch_block
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"detail".p(), rt::zeroed!(allocator<i8>))).0));
        assert_uses(error_var, initializer_list::of(&[catch_block, inner]));
        assert_uses(detail_var, initializer_list::of(&[inner]));
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_catch_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Catch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    635,
                ))
                .0,
            ),
            get_type_id_heap_snapshot_scopes_test(),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                635,
            ),
            SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                635,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestCatchTest>(
                    TestFactoryImpl::<HeapSnapshotScopesTestCatchTest>::new_heap_snapshot_scopes_test_catch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapSnapshotScopesTestCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestCatchTestVtable {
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
pub struct HeapSnapshotScopesTestNestedFunctionsTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestNestedFunctionsTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestNestedFunctionsTest {
    pub unsafe fn test_body(&self) {
        let nested_inner_fn = self.run_js_for_closure(c"function outer() {\n  let outerCaptured = 1;\n  return function inner() {\n    let innerCaptured = 2;\n    return function nested_inner() {\n      return outerCaptured + innerCaptured;\n    };\n  };\n}\nouter()();\n".p());
        self.take_heap_snapshot();
        let nested_inner = self.get_scope_for_closure(nested_inner_fn.deref());
        let inner = nested_inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner.p(),
            SnapshotSourceScopeData,
            c"inner",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            687
        );
        let outer = inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            689
        );
        let outer_captured = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"outerCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let inner_captured = inner.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"innerCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // inner does not use outerCaptured directly; nested_inner uses both.
        assert_uses(outer_captured, initializer_list::of(&[nested_inner]));
        assert_uses(inner_captured, initializer_list::of(&[nested_inner]));
        self.check_context_slots(nested_inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_nested_functions_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 669)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 669), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 669), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestNestedFunctionsTest>(TestFactoryImpl::<HeapSnapshotScopesTestNestedFunctionsTest>::new_heap_snapshot_scopes_test_nested_functions_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestNestedFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_NESTED_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestNestedFunctionsTestVtable {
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
pub struct HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function outer() {\n  let value = 1;\n  { value++; }\n  return function inner(value) {\n    return value;\n  };\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let inner = self.get_scope_for_closure(inner_fn.deref());
        // Neither outer's value nor inner's value should be context-allocated.
        expect_eq_6!(
            Ptr::null(),
            self.find_scope_with_context_var_in_script(
                inner,
                Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            SnapshotSourceScopeData,
            c"FindScopeWithContextVarInScript(inner, \"value\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            717
        );
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_block_and_shadowing_no_context_uses_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"BlockAndShadowingNoContextUses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 702)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 702), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 702), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest>(TestFactoryImpl::<HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest>::new_heap_snapshot_scopes_test_block_and_shadowing_no_context_uses_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_BLOCK_AND_SHADOWING_NO_CONTEXT_USES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestBlockAndShadowingNoContextUsesTestVtable {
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
pub struct HeapSnapshotScopesTestShadowingCapturedTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestShadowingCapturedTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestShadowingCapturedTest {
    pub unsafe fn test_body(&self) {
        let arrow_fn = self.run_js_for_closure(c"function outer() {\n  let value = 1;\n  function inner(value) {\n    return () => value;\n  }\n  return inner(2);\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let arrow = self.get_scope_for_closure(arrow_fn.deref());
        let inner = arrow.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner.p(),
            SnapshotSourceScopeData,
            c"inner",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            736
        );
        let outer = inner.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            738
        );
        expect_eq_6!(
            Ptr::null(),
            outer.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer->FindVariable(\"value\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            739
        );
        let value_var = inner
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            value_var.p(),
            VariableDefinition,
            c"value_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            742
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"inner".p(), c"arrow->parent".p(), inner.p(), arrow.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        743,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_uses(value_var, initializer_list::of(&[arrow]));
        self.check_context_slots(arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_shadowing_captured_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShadowingCaptured".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 721)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 721), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 721), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestShadowingCapturedTest>(TestFactoryImpl::<HeapSnapshotScopesTestShadowingCapturedTest>::new_heap_snapshot_scopes_test_shadowing_captured_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestShadowingCapturedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_SHADOWING_CAPTURED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestShadowingCapturedTestVtable {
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
pub struct HeapSnapshotScopesTestClassMethodsTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestClassMethodsTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestClassMethodsTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function outer() {\n  let instanceCaptured = 1;\n  let staticCaptured = 2;\n  let unused = 3;\n  class Target {\n    instanceMethod() {\n      return instanceCaptured;\n    }\n    static staticMethod() {\n      return staticCaptured;\n    }\n  }\n  return Target;\n}\nvar Target = outer();\n".p());
        let instance_method_fn = self.run_js_for_closure(c"new Target().instanceMethod".p());
        let static_method_fn = self.run_js_for_closure(c"Target.staticMethod".p());
        self.take_heap_snapshot();
        let instance_method = self.get_scope_for_closure(instance_method_fn.deref());
        let static_method = self.get_scope_for_closure(static_method_fn.deref());
        expect_ne!(
            instance_method.p(),
            static_method.p(),
            SnapshotSourceScopeData,
            c"instance_method",
            c"static_method",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            777
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"instance_method->parent".p(), c"static_method->parent".p(), instance_method.parent.p(), static_method.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        778,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let class_scope = instance_method.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            class_scope.p(),
            SnapshotSourceScopeData,
            c"class_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            781
        );
        let outer = class_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            783
        );
        let instance_captured = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"instanceCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let static_captured = outer.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"staticCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        expect_eq_6!(
            Ptr::null(),
            outer.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            789
        );
        assert_uses(instance_captured, initializer_list::of(&[instance_method]));
        assert_uses(static_captured, initializer_list::of(&[static_method]));
        self.check_context_slots(instance_method_fn);
        self.check_context_slots(static_method_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_class_methods_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClassMethods".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 748)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 748), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 748), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestClassMethodsTest>(TestFactoryImpl::<HeapSnapshotScopesTestClassMethodsTest>::new_heap_snapshot_scopes_test_class_methods_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestClassMethodsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CLASS_METHODS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestClassMethodsTestVtable {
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
pub struct HeapSnapshotScopesTestClassFieldInitializerTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestClassFieldInitializerTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestClassFieldInitializerTest {
    pub unsafe fn test_body(&self) {
        let arrow = self.run_js_for_closure(c"class Target {\n  instanceField = (() => {\n    let captured = 1;\n    let unused = 2;\n    return () => captured;\n  })();\n}\nnew Target().instanceField;\n".p());
        self.take_heap_snapshot();
        let inner_arrow = self.get_scope_for_closure(arrow.deref());
        let iife = inner_arrow.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            iife.p(),
            SnapshotSourceScopeData,
            c"iife",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            812
        );
        let captured = iife
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"captured".p(), rt::zeroed!(allocator<i8>))).0));
        expect_eq_6!(
            Ptr::null(),
            iife.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"iife->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            814
        );
        assert_uses(captured, initializer_list::of(&[inner_arrow]));
        self.check_context_slots(arrow);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_class_field_initializer_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClassFieldInitializer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 797)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 797), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 797), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestClassFieldInitializerTest>(TestFactoryImpl::<HeapSnapshotScopesTestClassFieldInitializerTest>::new_heap_snapshot_scopes_test_class_field_initializer_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestClassFieldInitializerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CLASS_FIELD_INITIALIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestClassFieldInitializerTestVtable {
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
pub struct HeapSnapshotScopesTestClassPrivateFieldsTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestClassPrivateFieldsTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestClassPrivateFieldsTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function outer() {\n  let outerCaptured = 1;\n  let outerUnused = 2;\n  class Target {\n    #x = 10;\n    #y = 20;\n    method() {\n      return this.#x + outerCaptured;\n    }\n  }\n  return Target;\n}\nvar Target = outer();\n".p());
        let method_fn = self.run_js_for_closure(c"new Target().method".p());
        self.take_heap_snapshot();
        let method_scope = self.get_scope_for_closure(method_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            method_scope.p(),
            SnapshotSourceScopeData,
            c"method_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            841
        );
        let class_scope = method_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            class_scope.p(),
            SnapshotSourceScopeData,
            c"class_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            844
        );
        let outer_scope = class_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            846
        );
        let outer_captured = outer_scope.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"outerCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_captured.p(),
            VariableDefinition,
            c"outer_captured",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            850
        );
        // Class scopes contain private fields and methods (#x, #y) for which uses
        // across closures are currently not tracked. Therefore, context variables
        // are omitted for class scopes to disable dead context analysis.
        expect_eq_6!(
            Ptr::null(),
            class_scope
                .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"#x".p(), rt::zeroed!(allocator<i8>))).0)),
            VariableDefinition,
            c"class_scope->FindVariable(\"#x\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            854
        );
        expect_eq_6!(
            Ptr::null(),
            class_scope
                .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"#y".p(), rt::zeroed!(allocator<i8>))).0)),
            VariableDefinition,
            c"class_scope->FindVariable(\"#y\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            855
        );
        assert_uses(outer_captured, initializer_list::of(&[method_scope]));
        self.check_context_slots(method_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_class_private_fields_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClassPrivateFields".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 820)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 820), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 820), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestClassPrivateFieldsTest>(TestFactoryImpl::<HeapSnapshotScopesTestClassPrivateFieldsTest>::new_heap_snapshot_scopes_test_class_private_fields_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestClassPrivateFieldsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CLASS_PRIVATE_FIELDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestClassPrivateFieldsTestVtable {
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
pub struct HeapSnapshotScopesTestDestructuringCapturedTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestDestructuringCapturedTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestDestructuringCapturedTest {
    pub unsafe fn test_body(&self) {
        let arrow = self.run_js_for_closure(c"function outer() {\n  let {a, b: [c], d = 4} = {a: 1, b: [2]};\n  let unused = 5;\n  return () => a + c + d;\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let arrow_scope = self.get_scope_for_closure(arrow.deref());
        let outer = arrow_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer.p(),
            SnapshotSourceScopeData,
            c"outer",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            875
        );
        let a_var =
            outer.find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"a".p(), rt::zeroed!(allocator<i8>))).0));
        let c_var =
            outer.find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))).0));
        let d_var =
            outer.find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"d".p(), rt::zeroed!(allocator<i8>))).0));
        expect_eq_6!(
            Ptr::null(),
            outer.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            880
        );
        assert_uses(a_var, initializer_list::of(&[arrow_scope]));
        assert_uses(c_var, initializer_list::of(&[arrow_scope]));
        assert_uses(d_var, initializer_list::of(&[arrow_scope]));
        self.check_context_slots(arrow);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_destructuring_captured_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DestructuringCaptured".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 862)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 862), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 862), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestDestructuringCapturedTest>(TestFactoryImpl::<HeapSnapshotScopesTestDestructuringCapturedTest>::new_heap_snapshot_scopes_test_destructuring_captured_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestDestructuringCapturedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_DESTRUCTURING_CAPTURED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestDestructuringCapturedTestVtable {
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
pub struct HeapSnapshotScopesTestModuleScopeTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestModuleScopeTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestModuleScopeTest {
    pub unsafe fn test_body(&self) {
        let module = self.run_module(c"let moduleVar = 1;\nlet unused = 2;\nexport function outer() {\n  let outerVar = 3;\n  function inner() {\n    return moduleVar + outerVar;\n  }\n  return inner;\n}\nexport const innerFn = outer();\n".p());
        let outer_fn = self.get_module_export(module, c"outer".p());
        let inner_fn = self.get_module_export(module, c"innerFn".p());
        self.take_heap_snapshot();
        let outer_scope = self.get_scope_for_closure(outer_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            909
        );
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner_scope.p(),
            SnapshotSourceScopeData,
            c"inner_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            912
        );
        let module_scope = outer_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            module_scope.p(),
            SnapshotSourceScopeData,
            c"module_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            915
        );
        expect_eq!(
            Ptr::to(&mut -2),
            module_scope.scope_id.p(),
            i32,
            i32,
            c"-2",
            c"module_scope->scope_id",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            916
        );
        expect_eq!(
            Ptr::to(&mut 0),
            module_scope.depth.p(),
            i32,
            i32,
            c"0",
            c"module_scope->depth",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            917
        );
        expect_eq_6!(
            Ptr::null(),
            module_scope.parent,
            SnapshotSourceScopeData,
            c"module_scope->parent",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            918
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"outer_scope".p(), c"inner_scope->parent".p(), outer_scope.p(), inner_scope.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        920,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let module_var = module_scope.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"moduleVar".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            module_var.p(),
            VariableDefinition,
            c"module_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            924
        );
        expect_eq!(
            Ptr::to(&mut 0),
            module_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"module_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            925
        );
        assert_uses(module_var, initializer_list::of(&[inner_scope]));
        let outer_var = outer_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"outerVar".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_var.p(),
            VariableDefinition,
            c"outer_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            929
        );
        expect_eq!(
            Ptr::to(&mut 0),
            outer_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"outer_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            930
        );
        assert_uses(outer_var, initializer_list::of(&[inner_scope]));
        expect_eq_6!(
            Ptr::null(),
            module_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"module_scope->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            933
        );
        self.check_context_slots(outer_fn);
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_module_scope_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 888)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 888), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 888), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestModuleScopeTest>(TestFactoryImpl::<HeapSnapshotScopesTestModuleScopeTest>::new_heap_snapshot_scopes_test_module_scope_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestModuleScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_MODULE_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestModuleScopeTestVtable {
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
pub struct HeapSnapshotScopesTestCapturedThisTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestCapturedThisTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestCapturedThisTest {
    pub unsafe fn test_body(&self) {
        let funcs = self.run_js_for_object::<JSArray>(c"function outer() {\n  const first = () => this;\n  const second = () => this;\n  return [first, second];\n}\nouter.call({a: 1});\n".p());
        self.take_heap_snapshot();
        let first_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                0,
            )
            .to_handle_checked_2(),
        ));
        let second_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                1,
            )
            .to_handle_checked_2(),
        ));
        let first_scope = self.get_scope_for_closure(first_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            first_scope.p(),
            SnapshotSourceScopeData,
            c"first_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            955
        );
        let second_scope = self.get_scope_for_closure(second_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            second_scope.p(),
            SnapshotSourceScopeData,
            c"second_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            957
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"first_scope->parent".p(), c"second_scope->parent".p(), first_scope.parent.p(), second_scope.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        959,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let outer_scope = first_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            961
        );
        let this_var = outer_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"this".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            this_var.p(),
            VariableDefinition,
            c"this_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            964
        );
        expect_eq!(
            Ptr::to(&mut 0),
            this_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"this_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            965
        );
        assert_uses(this_var, initializer_list::of(&[first_scope, second_scope]));
        self.check_context_slots(first_fn);
        self.check_context_slots(second_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_captured_this_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CapturedThis".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 938)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 938), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 938), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestCapturedThisTest>(TestFactoryImpl::<HeapSnapshotScopesTestCapturedThisTest>::new_heap_snapshot_scopes_test_captured_this_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestCapturedThisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestCapturedThisTestVtable {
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
pub struct HeapSnapshotScopesTestCapturedThisMultipleUsesTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestCapturedThisMultipleUsesTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestCapturedThisMultipleUsesTest {
    pub unsafe fn test_body(&self) {
        let arrow_fn =
            self.run_js_for_closure(c"function outer() {\n  return () => [this, this];\n}\nouter.call({a: 1});\n".p());
        self.take_heap_snapshot();
        let arrow_scope = self.get_scope_for_closure(arrow_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            arrow_scope.p(),
            SnapshotSourceScopeData,
            c"arrow_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            982
        );
        let outer_scope = arrow_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            985
        );
        let this_var = outer_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"this".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            this_var.p(),
            VariableDefinition,
            c"this_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            988
        );
        expect_eq!(
            Ptr::to(&mut 0),
            this_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"this_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            989
        );
        // The arrow function is only recorded once here (not both uses).
        assert_uses(this_var, initializer_list::of(&[arrow_scope]));
        self.check_context_slots(arrow_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_captured_this_multiple_uses_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CapturedThisMultipleUses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 972)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 972), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 972), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestCapturedThisMultipleUsesTest>(TestFactoryImpl::<HeapSnapshotScopesTestCapturedThisMultipleUsesTest>::new_heap_snapshot_scopes_test_captured_this_multiple_uses_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestCapturedThisMultipleUsesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_CAPTURED_THIS_MULTIPLE_USES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestCapturedThisMultipleUsesTestVtable {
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
pub struct HeapSnapshotScopesTestEvalScriptTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestEvalScriptTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestEvalScriptTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"eval(\n    'function evalOuter() {\\n' +\n    '  let evalVar = 1;\\n' +\n    '  let unused = 2;\\n' +\n    '  return function evalInner() {\\n' +\n    '    return evalVar;\\n' +\n    '  };\\n' +\n    '}\\n' +\n    'evalOuter();\\n');\n".p());
        self.take_heap_snapshot();
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner_scope.p(),
            SnapshotSourceScopeData,
            c"inner_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1011
        );
        let outer_scope = inner_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1014
        );
        let eval_scope = outer_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_scope.p(),
            SnapshotSourceScopeData,
            c"eval_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1017
        );
        expect_eq!(
            Ptr::to(&mut -2),
            eval_scope.scope_id.p(),
            i32,
            i32,
            c"-2",
            c"eval_scope->scope_id",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1018
        );
        expect_eq!(
            Ptr::to(&mut 0),
            eval_scope.depth.p(),
            i32,
            i32,
            c"0",
            c"eval_scope->depth",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1019
        );
        expect_eq_6!(
            Ptr::null(),
            eval_scope.parent,
            SnapshotSourceScopeData,
            c"eval_scope->parent",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1020
        );
        let eval_var = outer_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"evalVar".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_var.p(),
            VariableDefinition,
            c"eval_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1023
        );
        expect_eq!(
            Ptr::to(&mut 0),
            eval_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"eval_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1024
        );
        assert_uses(eval_var, initializer_list::of(&[inner_scope]));
        expect_eq_6!(
            Ptr::null(),
            outer_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"unused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer_scope->FindVariable(\"unused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1026
        );
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_eval_script_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"EvalScript".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 996)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 996), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 996), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestEvalScriptTest>(TestFactoryImpl::<HeapSnapshotScopesTestEvalScriptTest>::new_heap_snapshot_scopes_test_eval_script_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestEvalScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestEvalScriptTestVtable {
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
pub struct HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function outer() {\n  let outerVar = 1;\n  return eval(\n      'let evalVar = 2;\\n' +\n      'function inner() {\\n' +\n      '  return outerVar + evalVar;\\n' +\n      '}\\n' +\n      'inner;\\n');\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner_scope.p(),
            SnapshotSourceScopeData,
            c"inner_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1047
        );
        let eval_scope = inner_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_scope.p(),
            SnapshotSourceScopeData,
            c"eval_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1050
        );
        expect_eq!(
            Ptr::to(&mut -2),
            eval_scope.scope_id.p(),
            i32,
            i32,
            c"-2",
            c"eval_scope->scope_id",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1051
        );
        expect_eq!(
            Ptr::to(&mut 0),
            eval_scope.depth.p(),
            i32,
            i32,
            c"0",
            c"eval_scope->depth",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1052
        );
        expect_eq_6!(
            Ptr::null(),
            eval_scope.parent,
            SnapshotSourceScopeData,
            c"eval_scope->parent",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1053
        );
        let eval_var = eval_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"evalVar".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_var.p(),
            VariableDefinition,
            c"eval_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1056
        );
        expect_eq!(
            Ptr::to(&mut 0),
            eval_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"eval_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1057
        );
        assert_uses(eval_var, initializer_list::of(&[inner_scope]));
        let outer_fn = self.run_js_for_closure(c"outer".p());
        let outer_scope = self.get_scope_for_closure(outer_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1062
        );
        // Since outer calls eval directly, variable emission is disabled for its
        // scope to disable dead context analysis.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut outer_scope.variables.size()),
            u32,
            usize,
            c"0u",
            c"outer_scope->variables.size()",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1066
        );
        expect_eq_6!(
            Ptr::null(),
            outer_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"outerVar".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer_scope->FindVariable(\"outerVar\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1067
        );
        // Since eval scripts are parsed self-contained during heap snapshot
        // generation without deserializing the outer ScopeInfo chain, inner only
        // resolves uses of variables declared within the eval script (evalVar).
        // References to outerVar are unresolved / treated as dynamic globals.
        rt::scoped!(
            VectorI32PairI32,
            expected_uses =
                VectorI32PairI32::from_initializer_list_initializer_list_3(initializer_list::of(&[pair::with_t1(
                    eval_scope.scope_id,
                    eval_var.slot_index
                )]))
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_vector::<pair<i32, i32>>(c"inner_scope->uses".p(), c"expected_uses".p(), inner_scope.uses.p(), expected_uses.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        1076,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.check_context_slots(outer_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_eval_script_with_enclosing_scope_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"EvalScriptWithEnclosingScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1031)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1031), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1031), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest>(TestFactoryImpl::<HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest>::new_heap_snapshot_scopes_test_eval_script_with_enclosing_scope_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_EVAL_SCRIPT_WITH_ENCLOSING_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestEvalScriptWithEnclosingScopeTestVtable {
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
pub struct HeapSnapshotScopesTestStrictEvalScriptTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestStrictEvalScriptTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestStrictEvalScriptTest {
    pub unsafe fn test_body(&self) {
        // Eval inside a strict function inherits strict mode from the caller.
        // In strict mode eval, 'var' declarations are scoped to the eval scope
        // itself rather than leaking out, and can be allocated to context slots.
        let inner_fn = self.run_js_for_closure(c"function outer() {\n  'use strict';\n  return eval(\n      'var evalVar = 1;\\n' +\n      'function inner() {\\n' +\n      '  return evalVar;\\n' +\n      '}\\n' +\n      'inner;\\n');\n}\nouter();\n".p());
        self.take_heap_snapshot();
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner_scope.p(),
            SnapshotSourceScopeData,
            c"inner_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1100
        );
        let eval_scope = inner_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_scope.p(),
            SnapshotSourceScopeData,
            c"eval_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1103
        );
        expect_eq!(
            Ptr::to(&mut -2),
            eval_scope.scope_id.p(),
            i32,
            i32,
            c"-2",
            c"eval_scope->scope_id",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1104
        );
        expect_eq!(
            Ptr::to(&mut 0),
            eval_scope.depth.p(),
            i32,
            i32,
            c"0",
            c"eval_scope->depth",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1105
        );
        expect_eq_6!(
            Ptr::null(),
            eval_scope.parent,
            SnapshotSourceScopeData,
            c"eval_scope->parent",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1106
        );
        // In strict eval, 'var evalVar' is a local of the eval scope and allocated
        // to a context slot since 'inner' closes over it.
        let eval_var = eval_scope
            .find_variable(Ptr::to(&mut rt::scoped(string::with_value(c"evalVar".p(), rt::zeroed!(allocator<i8>))).0));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_var.p(),
            VariableDefinition,
            c"eval_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1111
        );
        expect_eq!(
            Ptr::to(&mut 0),
            eval_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"eval_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1112
        );
        assert_uses(eval_var, initializer_list::of(&[inner_scope]));
        let outer_fn = self.run_js_for_closure(c"outer".p());
        self.check_context_slots(outer_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_strict_eval_script_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrictEvalScript".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1081)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1081), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1081), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestStrictEvalScriptTest>(TestFactoryImpl::<HeapSnapshotScopesTestStrictEvalScriptTest>::new_heap_snapshot_scopes_test_strict_eval_script_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestStrictEvalScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_STRICT_EVAL_SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestStrictEvalScriptTestVtable {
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
pub struct HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest {
    pub unsafe fn test_body(&self) {
        // Test that direct eval in an inner scope disables variable emission
        // for both the inner scope and its enclosing outer scopes, while an
        // unaffected sibling function still has its context variables emitted.
        let funcs = self.run_js_for_object::<JSArray>(c"function enclosing() {\n  let outerVar = 1;\n  function middle() {\n    let middleVar = 2;\n    eval('middleVar');\n  }\n  function sibling() {\n    let siblingVar = 3;\n    return function innerOfSibling() {\n      return siblingVar;\n    };\n  }\n  middle();\n  const inner = sibling();\n  return [enclosing, middle, sibling, inner];\n}\nenclosing();\n".p());
        self.take_heap_snapshot();
        let enclosing_fn =
            <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
                JSReceiver::get_element(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_direct_handle_js_array(funcs),
                    0,
                )
                .to_handle_checked_2(),
            ));
        let middle_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                1,
            )
            .to_handle_checked_2(),
        ));
        let sibling_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                2,
            )
            .to_handle_checked_2(),
        ));
        let inner_fn = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(funcs),
                3,
            )
            .to_handle_checked_2(),
        ));
        let enclosing_scope = self.get_scope_for_closure(enclosing_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            enclosing_scope.p(),
            SnapshotSourceScopeData,
            c"enclosing_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1155
        );
        // Both enclosing and middle contain or have inner scope calling eval,
        // so variable emission must be disabled for both.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut enclosing_scope.variables.size()),
            u32,
            usize,
            c"0u",
            c"enclosing_scope->variables.size()",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1159
        );
        expect_eq_6!(
            Ptr::null(),
            enclosing_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"outerVar".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"enclosing_scope->FindVariable(\"outerVar\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1160
        );
        let middle_scope = self.get_scope_for_closure(middle_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            middle_scope.p(),
            SnapshotSourceScopeData,
            c"middle_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1163
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"enclosing_scope".p(), c"middle_scope->parent".p(), enclosing_scope.p(), middle_scope.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        1164,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut middle_scope.variables.size()),
            u32,
            usize,
            c"0u",
            c"middle_scope->variables.size()",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1165
        );
        expect_eq_6!(
            Ptr::null(),
            middle_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"middleVar".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"middle_scope->FindVariable(\"middleVar\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1166
        );
        // The sibling function does not call eval and none of its inner scopes
        // call eval, so its context variables must still be emitted.
        let sibling_scope = self.get_scope_for_closure(sibling_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            sibling_scope.p(),
            SnapshotSourceScopeData,
            c"sibling_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1172
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"enclosing_scope".p(), c"sibling_scope->parent".p(), enclosing_scope.p(), sibling_scope.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        1173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let sibling_var = sibling_scope.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"siblingVar".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            sibling_var.p(),
            VariableDefinition,
            c"sibling_var",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1177
        );
        expect_eq!(
            Ptr::to(&mut 0),
            sibling_var.slot_index.p(),
            i32,
            i32,
            c"0",
            c"sibling_var->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1178
        );
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner_scope.p(),
            SnapshotSourceScopeData,
            c"inner_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1181
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SnapshotSourceScopeData>, Ptr<SnapshotSourceScopeData>, ()>(c"sibling_scope".p(), c"inner_scope->parent".p(), sibling_scope.p(), inner_scope.parent.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(),
                        1182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_uses(sibling_var, initializer_list::of(&[inner_scope]));
        self.check_context_slots(enclosing_fn);
        self.check_context_slots(middle_fn);
        self.check_context_slots(sibling_fn);
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_direct_eval_disables_variable_emission_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DirectEvalDisablesVariableEmission".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1119)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1119), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest>(TestFactoryImpl::<HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest>::new_heap_snapshot_scopes_test_direct_eval_disables_variable_emission_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_DIRECT_EVAL_DISABLES_VARIABLE_EMISSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestDirectEvalDisablesVariableEmissionTestVtable {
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
pub struct HeapSnapshotScopesTestWithStatementTest {
    pub base: HeapSnapshotScopesTest,
}

rt::derives!(HeapSnapshotScopesTestWithStatementTest, base: HeapSnapshotScopesTest);

impl HeapSnapshotScopesTestWithStatementTest {
    pub unsafe fn test_body(&self) {
        let inner_fn = self.run_js_for_closure(c"function outer(obj) {\n  let outerCaptured = 1;\n  let outerUnused = 2;\n  with (obj) {\n    return function inner() {\n      return outerCaptured;\n    };\n  }\n}\nouter({a: 10});\n".p());
        self.take_heap_snapshot();
        let inner_scope = self.get_scope_for_closure(inner_fn.deref());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            inner_scope.p(),
            SnapshotSourceScopeData,
            c"inner_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1207
        );
        let with_scope = inner_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            with_scope.p(),
            SnapshotSourceScopeData,
            c"with_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1210
        );
        expect_true!(
            with_scope.variables.empty(),
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            c"with_scope->variables.empty()",
            1211
        );
        let outer_scope = with_scope.parent;
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_scope.p(),
            SnapshotSourceScopeData,
            c"outer_scope",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1214
        );
        let outer_captured = outer_scope.find_variable(Ptr::to(
            &mut rt::scoped(string::with_value(c"outerCaptured".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            outer_captured.p(),
            VariableDefinition,
            c"outer_captured",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1218
        );
        expect_eq!(
            Ptr::to(&mut 0),
            outer_captured.slot_index.p(),
            i32,
            i32,
            c"0",
            c"outer_captured->slot_index",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1219
        );
        expect_eq_6!(
            Ptr::null(),
            outer_scope.find_variable(Ptr::to(
                &mut rt::scoped(string::with_value(c"outerUnused".p(), rt::zeroed!(allocator<i8>))).0
            )),
            VariableDefinition,
            c"outer_scope->FindVariable(\"outerUnused\")",
            c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc",
            1220
        );
        // The potential use of outerCaptured should be reported.
        assert_uses(outer_captured, initializer_list::of(&[inner_scope]));
        self.check_context_slots(inner_fn);
    }
}

pub static HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_scopes_test_with_statement_test_test_info() {
    *HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotScopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WithStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1191)).0), get_type_id_heap_snapshot_scopes_test(), SuiteApiResolver::<HeapSnapshotScopesTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1191), SuiteApiResolver::<HeapSnapshotScopesTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-scopes-unittest.cc".p(), 1191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotScopesTestWithStatementTest>(TestFactoryImpl::<HeapSnapshotScopesTestWithStatementTest>::new_heap_snapshot_scopes_test_with_statement_test())).0).release().cast())
    };
}

impl HeapSnapshotScopesTestWithStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotScopesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SCOPES_TEST_WITH_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotScopesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotScopesTestWithStatementTestVtable {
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
