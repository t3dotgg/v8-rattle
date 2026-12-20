// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-block-list.cc

use crate::lib::optional::{__optional_storage_base, optional};
use crate::src::base::strong_alias::CreateSourcePositions;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::common::globals::VariableLocation;
use crate::src::debug::debug_scope_info::{DebugScriptScope, ensure_debug_script_scope_info, find_closure_scope};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object};
use crate::src::objects::hole::TheHole;
use crate::src::objects::objects::is_string_set_heap_object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;

/// Collects stack-allocated parameters and locals from `scope` into `blocklist`.
/// Hidden scopes are not skipped here: synthetic variables are filtered out, and
/// redeclared names across parent/child scopes are idempotent in the StringSet,
/// achieving the same shadowing alignment as is_debugger_visible_parent without
/// needing pairwise scope comparison.
pub unsafe fn add_scope_stack_locals_to_block_list(
    isolate: *mut Isolate,
    mut blocklist: Handle<StringSet>,
    scope: DebugScriptScope,
) -> Handle<StringSet> {
    if DebugScriptScope::is_script_scope(&raw const scope) {
        return blocklist;
    }
    let mut i: i32 = 0;
    while i < DebugScriptScope::variable_count(&raw const scope) {
        'next: {
            let var = DebugScriptScope::variable(&raw const scope, i);
            if var.is_synthetic && !var.is_receiver {
                break 'next;
            }
            if matches!(var.location, VariableLocation::PARAMETER | VariableLocation::LOCAL) {
                let name = DirectHandle::with_object(<Tagged<String>>::from_tagged(var.name), isolate);
                blocklist = StringSet::add(isolate, blocklist, name);
            }
        }
        i += 1;
    }
    blocklist
}

pub unsafe fn ensure_locals_block_list(
    isolate: *mut Isolate,
    shared_info: DirectHandle<SharedFunctionInfo>,
) -> Handle<StringSet> {
    let mut is_compiled_scope =
        SharedFunctionInfo::is_compiled_scope_isolate(shared_info.arrow().arrow().arrow(), isolate);
    if !is_compiled_scope.is_compiled()
        && !Compiler::compile_shared_function_info(
            isolate,
            handle::<SharedFunctionInfo, Tagged<SharedFunctionInfo>>(shared_info.deref(), isolate),
            ClearExceptionFlag::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
            CreateSourcePositions::new(false),
        )
    {
        return StringSet::make(isolate);
    }
    let closure_scope_info =
        DirectHandle::with_object(SharedFunctionInfo::scope_info(shared_info.arrow().arrow().arrow()), isolate);
    let existing = Isolate::locals_block_list_cache_get(isolate, closure_scope_info);
    if is_string_set_heap_object(existing.base) {
        return handle::<StringSet, Tagged<StringSet>>(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(existing),
            isolate,
        );
    }
    if !is_script_heap_object(SharedFunctionInfo::script(shared_info.arrow().arrow().arrow())) {
        return StringSet::make(isolate);
    }
    let script = DirectHandle::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(shared_info.arrow().arrow().arrow())),
        isolate,
    );
    let debug_scope_info = ensure_debug_script_scope_info(isolate, script);
    if debug_scope_info.base.is_null() {
        return StringSet::make(isolate);
    }
    let mut closure_scope = find_closure_scope(DirectHandle::from_handle(debug_scope_info), shared_info.deref());
    // DCHECK(closure_scope.has_value());
    if !__optional_storage_base::has_value_2(&raw const closure_scope.base.base.base.base.base) {
        return StringSet::make(isolate);
    }
    let mut current_scope_info = closure_scope_info;
    let mut current_blocklist = StringSet::make(isolate);
    let mut closure_blocklist = Handle::<StringSet>::new();
    let mut scope = closure_scope;
    while __optional_storage_base::has_value_2(&raw const scope.base.base.base.base.base) {
        if (*optional::arrow_mut(&raw mut scope)).scope_index()
            != (*optional::arrow_mut(&raw mut closure_scope)).scope_index()
            && DebugScriptScope::needs_context(optional::arrow_mut(&raw mut scope))
        {
            // DCHECK(current_scope_info->has_outer_scope_info());
            let next_scope_info = DirectHandle::with_object(
                ScopeInfo::outer_scope_info_2(current_scope_info.arrow().arrow().arrow()),
                isolate,
            );
            // DCHECK_EQ(scope->unique_id_in_script(), next_scope_info->unique_id_in_script());
            Isolate::locals_block_list_cache_set(
                isolate,
                current_scope_info,
                next_scope_info,
                DirectHandle::from_handle(current_blocklist),
            );
            if closure_blocklist.base.is_null() {
                closure_blocklist = current_blocklist;
            }
            current_scope_info = next_scope_info;
            current_blocklist = StringSet::make(isolate);
        }
        current_blocklist =
            add_scope_stack_locals_to_block_list(isolate, current_blocklist, *optional::deref_mut_2(&raw mut scope));
        scope = DebugScriptScope::parent(optional::arrow_mut(&raw mut scope));
    }
    let outer_scope_info: DirectHandle<ScopeInfo> =
        if ScopeInfo::has_outer_scope_info(current_scope_info.arrow().arrow().arrow()) {
            direct_handle_tagged::<ScopeInfo, Tagged<ScopeInfo>>(
                ScopeInfo::outer_scope_info_2(current_scope_info.arrow().arrow().arrow()),
                isolate,
            )
        } else {
            DirectHandle::<ScopeInfo>::new()
        };
    Isolate::locals_block_list_cache_set(
        isolate,
        current_scope_info,
        outer_scope_info,
        DirectHandle::from_handle(current_blocklist),
    );
    if closure_blocklist.base.is_null() {
        closure_blocklist = current_blocklist;
    }
    closure_blocklist
}

pub unsafe fn calculate_scope_block_list(isolate: *mut Isolate, scope: DebugScriptScope) -> Handle<StringSet> {
    let mut blocklist = StringSet::make(isolate);
    let mut current = optional::from_value_ref(scope);
    while __optional_storage_base::has_value_2(&raw const current.base.base.base.base.base)
        && !DebugScriptScope::needs_context(optional::arrow_mut(&raw mut current))
    {
        blocklist = add_scope_stack_locals_to_block_list(isolate, blocklist, *optional::deref_mut_2(&raw mut current));
        current = DebugScriptScope::parent(optional::arrow_mut(&raw mut current));
    }
    blocklist
}
