// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-block-list.cc

use crate::lib::optional::optional_3;
use crate::src::base::strong_alias::CreateSourcePositions;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::common::globals::VariableLocation;
use crate::src::debug::debug_scope_info::{DebugScriptScope, ensure_debug_script_scope_info, find_closure_scope};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged, handle};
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
use rt::{Place as _, Ptr, Text as _};

/// Collects stack-allocated parameters and locals from `scope` into `blocklist`.
/// Hidden scopes are not skipped here: synthetic variables are filtered out, and
/// redeclared names across parent/child scopes are idempotent in the StringSet,
/// achieving the same shadowing alignment as is_debugger_visible_parent without
/// needing pairwise scope comparison.
pub unsafe fn add_scope_stack_locals_to_block_list(
    isolate: Ptr<Isolate>,
    mut blocklist: Handle_2<StringSet>,
    scope: DebugScriptScope,
) -> Handle_2<StringSet> {
    if scope.is_script_scope() {
        return blocklist;
    }
    let mut i: i32 = 0;
    while i < scope.variable_count() {
        'next: {
            let var = scope.variable(i);
            if var.is_synthetic && !var.is_receiver {
                break 'next;
            }
            if matches!(var.location, VariableLocation::PARAMETER | VariableLocation::LOCAL) {
                let name = <DirectHandle<String>>::with_object(<Tagged<String>>::from_tagged(var.name), isolate);
                blocklist = StringSet::add(isolate, blocklist, name);
            }
        }
        i += 1;
    }
    blocklist
}

pub unsafe fn ensure_locals_block_list(
    isolate: Ptr<Isolate>,
    shared_info: DirectHandle<SharedFunctionInfo>,
) -> Handle_2<StringSet> {
    let mut is_compiled_scope = shared_info.is_compiled_scope_isolate(isolate);
    if !is_compiled_scope.is_compiled()
        && !Compiler::compile_shared_function_info(
            isolate,
            handle(shared_info.deref(), isolate),
            ClearExceptionFlag::CLEAR_EXCEPTION,
            is_compiled_scope.p(),
            CreateSourcePositions::new(false),
        )
    {
        return StringSet::make(isolate);
    }
    let closure_scope_info = <DirectHandle<ScopeInfo>>::with_object(shared_info.scope_info(), isolate);
    let existing = isolate.locals_block_list_cache_get(closure_scope_info);
    if is_string_set_heap_object(existing.base) {
        return handle(cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(existing), isolate);
    }
    if !is_script_heap_object(shared_info.script()) {
        return StringSet::make(isolate);
    }
    let script = <DirectHandle<Script>>::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
        isolate,
    );
    let debug_scope_info = ensure_debug_script_scope_info(isolate, script);
    if debug_scope_info.base.is_null() {
        return StringSet::make(isolate);
    }
    let closure_scope = find_closure_scope(DirectHandle::from_handle(debug_scope_info), shared_info.deref());
    // DCHECK(closure_scope.has_value());
    if !closure_scope.base.has_value_2() {
        return StringSet::make(isolate);
    }
    let mut current_scope_info = closure_scope_info;
    let mut current_blocklist = StringSet::make(isolate);
    let mut closure_blocklist = Handle_2::<StringSet>::new();
    let mut scope = closure_scope;
    while scope.base.has_value_2() {
        if scope.arrow_mut_2().scope_index() != closure_scope.arrow_mut_2().scope_index()
            && scope.arrow_mut_2().needs_context()
        {
            // DCHECK(current_scope_info->has_outer_scope_info());
            let next_scope_info =
                <DirectHandle<ScopeInfo>>::with_object(current_scope_info.outer_scope_info_2(), isolate);
            // DCHECK_EQ(scope->unique_id_in_script(), next_scope_info->unique_id_in_script());
            isolate.locals_block_list_cache_set(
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
        current_blocklist = add_scope_stack_locals_to_block_list(isolate, current_blocklist, *scope.deref_mut());
        scope = scope.arrow_mut_2().parent();
    }
    let outer_scope_info: DirectHandle<ScopeInfo> = if current_scope_info.has_outer_scope_info() {
        direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(current_scope_info.outer_scope_info_2(), isolate)
    } else {
        <DirectHandle<ScopeInfo>>::new()
    };
    isolate.locals_block_list_cache_set(
        current_scope_info,
        outer_scope_info,
        DirectHandle::from_handle(current_blocklist),
    );
    if closure_blocklist.base.is_null() {
        closure_blocklist = current_blocklist;
    }
    closure_blocklist
}

pub unsafe fn calculate_scope_block_list(isolate: Ptr<Isolate>, scope: DebugScriptScope) -> Handle_2<StringSet> {
    let mut blocklist = StringSet::make(isolate);
    let mut current = optional_3::from_value_2(scope);
    while current.base.has_value_2() && !current.arrow_mut_2().needs_context() {
        blocklist = add_scope_stack_locals_to_block_list(isolate, blocklist, *current.deref_mut());
        current = current.arrow_mut_2().parent();
    }
    blocklist
}
