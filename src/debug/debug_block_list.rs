// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-block-list.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_DebugScriptScope};
use crate::opaque::CreateSourcePositionsTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::globals::{LOCAL, PARAMETER};
use crate::src::debug::debug_scope_info::{DebugScriptScope, EnsureDebugScriptScopeInfo, FindClosureScope};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::heap_object::IsScript_Tagged_HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::objects::IsStringSet_Tagged_HeapObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;

/// Collects stack-allocated parameters and locals from `scope` into `blocklist`.
/// Hidden scopes are not skipped here: synthetic variables are filtered out, and
/// redeclared names across parent/child scopes are idempotent in the StringSet,
/// achieving the same shadowing alignment as IsDebuggerVisibleParent without
/// needing pairwise scope comparison.
pub unsafe fn AddScopeStackLocalsToBlockList(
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
            if var.location == PARAMETER || var.location == LOCAL {
                let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                        var.name,
                    ),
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
    shared_info: DirectHandle<SharedFunctionInfo>,
) -> Handle<StringSet> {
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
    );
    if !is_compiled_scope.is_compiled()
        && !Compiler::Compile_Handle_SharedFunctionInfo(
            isolate,
            internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
                shared_info.internal_op_deref_const_6bcd5(),
                isolate,
            ),
            Compiler::CLEAR_EXCEPTION,
            &raw mut is_compiled_scope,
            StrongAlias::<CreateSourcePositionsTag, bool>::base_new_T_68e01(false),
        )
    {
        return StringSet::New(isolate);
    }
    let closure_scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
        SharedFunctionInfo::scope_info(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let existing = Isolate::LocalsBlockListCacheGet(isolate, closure_scope_info);
    if IsStringSet_Tagged_HeapObject(existing.base) {
        return internal_handle_T_Isolate_ptr_72_3c72b::<StringSet>(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<TheHole, StringSet>, StringSet>(
                existing,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) {
        return StringSet::New(isolate);
    }
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let debug_scope_info = EnsureDebugScriptScopeInfo(isolate, script);
    if debug_scope_info.base.is_null() {
        return StringSet::New(isolate);
    }
    let mut closure_scope = FindClosureScope(
        DirectHandle::<DebugScriptScopeInfo>::internal_new_T_674_f08ef(debug_scope_info),
        shared_info.internal_op_deref_const_6bcd5(),
    );
    if !__optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
        &raw const closure_scope.base.base.base.base.base,
    ) {
        return StringSet::New(isolate);
    }
    let mut current_scope_info = closure_scope_info;
    let mut current_blocklist = StringSet::New(isolate);
    let mut closure_blocklist = Handle::<StringSet>::new();
    let mut scope = closure_scope;
    while __optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
        &raw const scope.base.base.base.base.base,
    ) {
        if (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut scope)).scope_index()
            != (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut closure_scope)).scope_index()
            && DebugScriptScope::needs_context(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
                &raw mut scope,
            ))
        {
            let next_scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
                ScopeInfo::OuterScopeInfo(current_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            Isolate::LocalsBlockListCacheSet(
                isolate,
                current_scope_info,
                next_scope_info,
                DirectHandle::<StringSet>::internal_new_T_674_f08ef(current_blocklist),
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
            *__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut scope),
        );
        scope = DebugScriptScope::parent(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut scope));
    }
    let outer_scope_info: DirectHandle<ScopeInfo> =
        if ScopeInfo::HasOuterScopeInfo(current_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ScopeInfo>(
                ScopeInfo::OuterScopeInfo(current_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            )
        } else {
            DirectHandle::<ScopeInfo>::new()
        };
    Isolate::LocalsBlockListCacheSet(
        isolate,
        current_scope_info,
        outer_scope_info,
        DirectHandle::<StringSet>::internal_new_T_674_f08ef(current_blocklist),
    );
    if closure_blocklist.base.is_null() {
        closure_blocklist = current_blocklist;
    }
    closure_blocklist
}

pub unsafe fn CalculateScopeBlockList(isolate: *mut Isolate, scope: DebugScriptScope) -> Handle<StringSet> {
    let mut blocklist = StringSet::New(isolate);
    let mut current = __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(scope);
    while __optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
        &raw const current.base.base.base.base.base,
    ) && !DebugScriptScope::needs_context(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
        &raw mut current,
    )) {
        blocklist = AddScopeStackLocalsToBlockList(
            isolate,
            blocklist,
            *__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut current),
        );
        current =
            DebugScriptScope::parent(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut current));
    }
    blocklist
}
