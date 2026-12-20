// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-block-list.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::CreateSourcePositions;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{LOCAL, PARAMETER};
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_DebugScriptScope, optional_DebugScriptScope};
use crate::src::debug::debug_scope_info::{DebugScriptScope, EnsureDebugScriptScopeInfo, FindClosureScope};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_DebugScriptScopeInfo, DirectHandle_ScopeInfo, DirectHandle_Script, DirectHandle_SharedFunctionInfo,
    DirectHandle_StringSet, DirectHandle_String_, Handle_StringSet, direct_handle_ScopeInfo, handle_SharedFunctionInfo,
    handle_StringSet,
};
use crate::src::objects::casting::{Cast_Script_HeapObject_Tagged, Cast_StringSet_99a6};
use crate::src::objects::heap_object::IsScript_Tagged_HeapObject;
use crate::src::objects::objects::IsStringSet_Tagged_HeapObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::Tagged_String_;

// Collects stack-allocated parameters and locals from `scope` into `blocklist`.
// Hidden scopes are not skipped here: synthetic variables are filtered out, and
// redeclared names across parent/child scopes are idempotent in the StringSet,
// achieving the same shadowing alignment as IsDebuggerVisibleParent without
// needing pairwise scope comparison.
pub unsafe fn AddScopeStackLocalsToBlockList(
    isolate: *mut Isolate,
    mut blocklist: Handle_StringSet,
    scope: DebugScriptScope,
) -> Handle_StringSet {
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
            if var.location == PARAMETER || var.location == LOCAL {
                let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                    Tagged_String_::new_InternalizedString(var.name),
                    isolate,
                );
                blocklist = StringSet::Add(isolate, blocklist, name);
            }
        }
        i = i.wrapping_add(1);
    }
    blocklist
}

pub unsafe fn EnsureLocalsBlockList(
    isolate: *mut Isolate,
    shared_info: DirectHandle_SharedFunctionInfo,
) -> Handle_StringSet {
    let mut is_compiled_scope =
        SharedFunctionInfo::is_compiled_scope_Isolate(shared_info.op_arrow().op_arrow().op_arrow(), isolate);
    if !is_compiled_scope.is_compiled()
        && !Compiler::Compile_Handle_SharedFunctionInfo(
            isolate,
            handle_SharedFunctionInfo(shared_info.op_deref(), isolate),
            Compiler::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
            CreateSourcePositions::new(false),
        )
    {
        return StringSet::New(isolate);
    }
    let closure_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
        SharedFunctionInfo::scope_info(shared_info.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let existing = Isolate::LocalsBlockListCacheGet(isolate, closure_scope_info);
    if IsStringSet_Tagged_HeapObject(existing.base) {
        return handle_StringSet(Cast_StringSet_99a6(existing, SourceLocation::CurrentIfDebug()), isolate);
    }
    if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow())) {
        return StringSet::New(isolate);
    }
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let debug_scope_info = EnsureDebugScriptScopeInfo(isolate, script);
    if debug_scope_info.base.is_null() {
        return StringSet::New(isolate);
    }
    let mut closure_scope = FindClosureScope(
        DirectHandle_DebugScriptScopeInfo::new_DebugScriptScopeInfo(debug_scope_info),
        shared_info.op_deref(),
    );
    if !__optional_storage_base_DebugScriptScope::has_value(&raw const closure_scope.base.base.base.base.base) {
        return StringSet::New(isolate);
    }
    let mut current_scope_info = closure_scope_info;
    let mut current_blocklist = StringSet::New(isolate);
    let mut closure_blocklist = Handle_StringSet::new();
    let mut scope = closure_scope;
    while __optional_storage_base_DebugScriptScope::has_value(&raw const scope.base.base.base.base.base) {
        if (*optional_DebugScriptScope::op_arrow(&raw mut scope)).scope_index()
            != (*optional_DebugScriptScope::op_arrow(&raw mut closure_scope)).scope_index()
            && DebugScriptScope::needs_context(optional_DebugScriptScope::op_arrow(&raw mut scope))
        {
            let next_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
                ScopeInfo::OuterScopeInfo(current_scope_info.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            Isolate::LocalsBlockListCacheSet(
                isolate,
                current_scope_info,
                next_scope_info,
                DirectHandle_StringSet::new_StringSet(current_blocklist),
            );
            if closure_blocklist.base.is_null() {
                closure_blocklist = current_blocklist;
            }
            current_scope_info = next_scope_info;
            current_blocklist = StringSet::New(isolate);
        }
        current_blocklist = AddScopeStackLocalsToBlockList(
            isolate,
            current_blocklist,
            *optional_DebugScriptScope::op_deref(&raw mut scope),
        );
        scope = DebugScriptScope::parent(optional_DebugScriptScope::op_arrow(&raw mut scope));
    }
    let outer_scope_info: DirectHandle_ScopeInfo =
        if ScopeInfo::HasOuterScopeInfo(current_scope_info.op_arrow().op_arrow().op_arrow()) {
            direct_handle_ScopeInfo(
                ScopeInfo::OuterScopeInfo(current_scope_info.op_arrow().op_arrow().op_arrow()),
                isolate,
            )
        } else {
            DirectHandle_ScopeInfo::new()
        };
    Isolate::LocalsBlockListCacheSet(
        isolate,
        current_scope_info,
        outer_scope_info,
        DirectHandle_StringSet::new_StringSet(current_blocklist),
    );
    if closure_blocklist.base.is_null() {
        closure_blocklist = current_blocklist;
    }
    closure_blocklist
}

pub unsafe fn CalculateScopeBlockList(isolate: *mut Isolate, scope: DebugScriptScope) -> Handle_StringSet {
    let mut blocklist = StringSet::New(isolate);
    let mut current = optional_DebugScriptScope::new_DebugScriptScope_ref_0(scope);
    while __optional_storage_base_DebugScriptScope::has_value(&raw const current.base.base.base.base.base)
        && !DebugScriptScope::needs_context(optional_DebugScriptScope::op_arrow(&raw mut current))
    {
        blocklist =
            AddScopeStackLocalsToBlockList(isolate, blocklist, *optional_DebugScriptScope::op_deref(&raw mut current));
        current = DebugScriptScope::parent(optional_DebugScriptScope::op_arrow(&raw mut current));
    }
    blocklist
}
