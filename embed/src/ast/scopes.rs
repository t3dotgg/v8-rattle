// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/scopes.cc, src/ast/scopes.h
// What libv8.so has in another form than src/ast/scopes.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl DeclarationScope {
    /// Allocate ScopeInfos for top scope and any inner scopes that need them.
    /// Does nothing if ScopeInfo is already allocated.
    pub unsafe fn allocate_scope_infos_isolate(
        parse_info: *mut ParseInfo,
        script: DirectHandle<Script>,
        isolate: *mut Isolate,
    ) {
        let scope = FunctionLiteral::scope(ParseInfo::literal(parse_info));
        // No one else should have allocated a scope info for this scope yet.
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !(*scope).base.outer_scope.is_null() {
            let outer = Scope::get_outer_scope_with_context(scope as *mut Scope);
            if !outer.is_null() {
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle::<ScopeInfo>((*outer).scope_info);
                check!(
                    !ScopeInfo::is_empty(outer_scope.to_handle_checked().arrow().arrow()),
                    c"!outer_scope.ToHandleChecked()->IsEmpty()"
                );
            }
        }
        let infos = Script::infos(script.arrow().arrow().arrow());
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(infos.arrow() as *const FixedArrayBase)) != 0 {
            let parse_info_sfi = FunctionLiteral::shared_function_info(ParseInfo::literal(parse_info)).deref();
            let outer: Tagged<ScopeInfo> = if SharedFunctionInfo::has_outer_scope_info(parse_info_sfi.arrow()) {
                SharedFunctionInfo::get_outer_scope_info(parse_info_sfi.arrow())
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info));
            while i <= ParseInfo::max_info_id(parse_info) {
                'next: {
                    let maybe_info =
                        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get_with_acquire_load_tag::<
                            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                        >(
                            infos.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, i as u32, ACQUIRE_LOAD
                        );
                    if maybe_info.base.is_weak_weak() {
                        let info =
                            TaggedObject::from_tagged_impl(maybe_info.base.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            TaggedObject,
                            CastTraitsImpl<SharedFunctionInfo>,
                            Object,
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            (),
                            (),
                            (),
                        >(info)
                        {
                            let sfi =
                                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(info);
                            if SharedFunctionInfo::has_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::scope_info(sfi.arrow())
                            } else if SharedFunctionInfo::has_outer_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::get_outer_scope_info(sfi.arrow())
                            } else {
                                break 'next;
                            }
                        } else {
                            cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(info)
                        };
                        loop {
                            if scope_info.base.base.eq(outer.base.base) {
                                break;
                            }
                            let id = ScopeInfo::unique_id_in_script(scope_info.arrow());
                            let it =
                                UnorderedMapScopeInfoHandle::find_mut_i32(&raw mut scope_infos_to_reuse, &raw const id);
                            if !eq::<i32, Handle<ScopeInfo>>(
                                it,
                                UnorderedMapScopeInfoHandle::end_mut(&raw mut scope_infos_to_reuse),
                            ) {
                                if (*it.arrow()).second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes = ScopeInfo::equals(
                                    (*it.arrow()).second.arrow().arrow(),
                                    scope_info,
                                    &raw mut last_checked_field_index,
                                );
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_name_or_url = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(Script::get_name_or_source_url(script.arrow().arrow().arrow())) {
                                    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                                        &raw mut script_name_or_url,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<TaggedObject, Tagged<String>, String, Object>(
                                                Script::get_name_or_source_url(script.arrow().arrow().arrow()),
                                            )
                                            .arrow(),
                                            &raw mut script_name_or_url_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_source_length: usize = 0;
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, function_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(Script::source(script.arrow().arrow().arrow()).base) {
                                    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                                        &raw mut script_source,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<
                                                TaggedUnion<Union<String, Undefined>>,
                                                Tagged<String>,
                                                String,
                                                Union<String, Undefined>,
                                            >(Script::source(
                                                script.arrow().arrow().arrow(),
                                            ))
                                            .arrow(),
                                            &raw mut script_source_length,
                                        ))
                                        .0,
                                    );
                                    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                                        &raw mut function_source,
                                        &mut rt::scoped(String::to_c_string_u32(
                                            cast::<
                                                TaggedUnion<Union<String, Undefined>>,
                                                Tagged<String>,
                                                String,
                                                Union<String, Undefined>,
                                            >(Script::source(
                                                script.arrow().arrow().arrow(),
                                            ))
                                            .arrow(),
                                            SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as u32,
                                            SharedFunctionInfo::end_position(parse_info_sfi.arrow()).wrapping_sub(
                                                SharedFunctionInfo::start_position(parse_info_sfi.arrow()),
                                            ) as u32,
                                            &raw mut function_source_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::<usize, allocator<usize>>::from_initializer_list(initializer_list::of(&[
                                    HeapObject::ptr(scope_info.arrow() as *const HeapObject),
                                    HeapObject::ptr((*it.arrow()).second.arrow().arrow() as *const HeapObject),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info)) as usize,
                                    ParseInfo::max_info_id(parse_info) as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.base.ptr(),
                                    id as usize,
                                    if outer_scope.base.is_null() { 0 } else { HeapObject::ptr(outer_scope.to_handle_checked().arrow().arrow() as *const HeapObject) },
                                    0xcafe0002,
                                    if ScopeInfo::has_outer_scope_info(scope_info.arrow()) { ScopeInfo::outer_scope_info_2(scope_info.arrow()).base.base.ptr() } else { 0 },
                                    if ScopeInfo::has_outer_scope_info((*it.arrow()).second.arrow().arrow()) { ScopeInfo::outer_scope_info_2((*it.arrow()).second.arrow().arrow()).base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    HeapObject::ptr(script.arrow().arrow().arrow() as *const HeapObject),
                                    Script::get_name_or_source_url(script.arrow().arrow().arrow()).base.ptr(),
                                    SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as usize,
                                    SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as usize,
                                    0xcafe0004,
                                    Script::source(script.arrow().arrow().arrow()).base.base.ptr(),
                                    script_source.get() as usize,
                                    script_source_length,
                                    script_source.get().offset(SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as isize) as usize,
                                    script_source.get().offset(SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as isize) as usize,
                                    0xcafe0005,
                                    SharedFunctionInfo::name(parse_info_sfi.arrow()).base.base.ptr(),
                                    function_source.get() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length) as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length) as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = Isolate::get_main_thread_isolate_unsafe(isolate);
                                let mode = StackTraceMode::IncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        vector::<usize, allocator<usize>>::index_mut(&raw mut data, 0),
                                        vector::<usize, allocator<usize>>::size(&raw const data)
                                    )
                                );
                                StackTraceFailureMessage::print(message);
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    let object = V8::get_current_platform();
                                    ((**(object as *const *const PlatformVtable)).dump_without_crashing)(object);
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *UnorderedMapScopeInfoHandle::index_copy_i32(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            ) = handle::<Tagged<ScopeInfo>, ScopeInfo>(scope_info, isolate);
                            if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                                break;
                            }
                            scope_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        Scope::allocate_scope_infos_recursively::<Isolate>(
            scope as *mut Scope,
            isolate,
            outer_scope,
            &raw mut scope_infos_to_reuse,
        );
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if (*scope).base.scope_info.base.is_null() {
            (*scope).base.scope_info = ScopeInfo::create_isolate(
                isolate,
                Scope::zone(scope as *const Scope),
                scope as *mut Scope,
                MaybeDirectHandle::<ScopeInfo>::from_maybe_handle(outer_scope),
            );
        }
    }

    pub unsafe fn allocate_scope_infos_local_isolate(
        parse_info: *mut ParseInfo,
        script: DirectHandle<Script>,
        isolate: *mut LocalIsolate,
    ) {
        let scope = FunctionLiteral::scope(ParseInfo::literal(parse_info));
        // No one else should have allocated a scope info for this scope yet.
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !(*scope).base.outer_scope.is_null() {
            let outer = Scope::get_outer_scope_with_context(scope as *mut Scope);
            if !outer.is_null() {
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle::<ScopeInfo>((*outer).scope_info);
                check!(
                    !ScopeInfo::is_empty(outer_scope.to_handle_checked().arrow().arrow()),
                    c"!outer_scope.ToHandleChecked()->IsEmpty()"
                );
            }
        }
        let infos = Script::infos(script.arrow().arrow().arrow());
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(infos.arrow() as *const FixedArrayBase)) != 0 {
            let parse_info_sfi = FunctionLiteral::shared_function_info(ParseInfo::literal(parse_info)).deref();
            let outer: Tagged<ScopeInfo> = if SharedFunctionInfo::has_outer_scope_info(parse_info_sfi.arrow()) {
                SharedFunctionInfo::get_outer_scope_info(parse_info_sfi.arrow())
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info));
            while i <= ParseInfo::max_info_id(parse_info) {
                'next: {
                    let maybe_info =
                        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get_with_acquire_load_tag::<
                            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                        >(
                            infos.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, i as u32, ACQUIRE_LOAD
                        );
                    if maybe_info.base.is_weak_weak() {
                        let info =
                            TaggedObject::from_tagged_impl(maybe_info.base.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            TaggedObject,
                            CastTraitsImpl<SharedFunctionInfo>,
                            Object,
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            (),
                            (),
                            (),
                        >(info)
                        {
                            let sfi =
                                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(info);
                            if SharedFunctionInfo::has_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::scope_info(sfi.arrow())
                            } else if SharedFunctionInfo::has_outer_scope_info(sfi.arrow()) {
                                SharedFunctionInfo::get_outer_scope_info(sfi.arrow())
                            } else {
                                break 'next;
                            }
                        } else {
                            cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(info)
                        };
                        loop {
                            if scope_info.base.base.eq(outer.base.base) {
                                break;
                            }
                            let id = ScopeInfo::unique_id_in_script(scope_info.arrow());
                            let it =
                                UnorderedMapScopeInfoHandle::find_mut_i32(&raw mut scope_infos_to_reuse, &raw const id);
                            if !eq::<i32, Handle<ScopeInfo>>(
                                it,
                                UnorderedMapScopeInfoHandle::end_mut(&raw mut scope_infos_to_reuse),
                            ) {
                                if (*it.arrow()).second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes = ScopeInfo::equals(
                                    (*it.arrow()).second.arrow().arrow(),
                                    scope_info,
                                    &raw mut last_checked_field_index,
                                );
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_name_or_url = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(Script::get_name_or_source_url(script.arrow().arrow().arrow())) {
                                    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                                        &raw mut script_name_or_url,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<TaggedObject, Tagged<String>, String, Object>(
                                                Script::get_name_or_source_url(script.arrow().arrow().arrow()),
                                            )
                                            .arrow(),
                                            &raw mut script_name_or_url_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, script_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut script_source_length: usize = 0;
                                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, function_source = UniquePtrArray_2::<[i8; 0], *mut i8>::new());
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(Script::source(script.arrow().arrow().arrow()).base) {
                                    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                                        &raw mut script_source,
                                        &mut rt::scoped(String::to_c_string(
                                            cast::<
                                                TaggedUnion<Union<String, Undefined>>,
                                                Tagged<String>,
                                                String,
                                                Union<String, Undefined>,
                                            >(Script::source(
                                                script.arrow().arrow().arrow(),
                                            ))
                                            .arrow(),
                                            &raw mut script_source_length,
                                        ))
                                        .0,
                                    );
                                    UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                                        &raw mut function_source,
                                        &mut rt::scoped(String::to_c_string_u32(
                                            cast::<
                                                TaggedUnion<Union<String, Undefined>>,
                                                Tagged<String>,
                                                String,
                                                Union<String, Undefined>,
                                            >(Script::source(
                                                script.arrow().arrow().arrow(),
                                            ))
                                            .arrow(),
                                            SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as u32,
                                            SharedFunctionInfo::end_position(parse_info_sfi.arrow()).wrapping_sub(
                                                SharedFunctionInfo::start_position(parse_info_sfi.arrow()),
                                            ) as u32,
                                            &raw mut function_source_length,
                                        ))
                                        .0,
                                    );
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::<usize, allocator<usize>>::from_initializer_list(initializer_list::of(&[
                                    HeapObject::ptr(scope_info.arrow() as *const HeapObject),
                                    HeapObject::ptr((*it.arrow()).second.arrow().arrow() as *const HeapObject),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    FunctionLiteral::function_literal_id(ParseInfo::literal(parse_info)) as usize,
                                    ParseInfo::max_info_id(parse_info) as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.base.ptr(),
                                    id as usize,
                                    if outer_scope.base.is_null() { 0 } else { HeapObject::ptr(outer_scope.to_handle_checked().arrow().arrow() as *const HeapObject) },
                                    0xcafe0002,
                                    if ScopeInfo::has_outer_scope_info(scope_info.arrow()) { ScopeInfo::outer_scope_info_2(scope_info.arrow()).base.base.ptr() } else { 0 },
                                    if ScopeInfo::has_outer_scope_info((*it.arrow()).second.arrow().arrow()) { ScopeInfo::outer_scope_info_2((*it.arrow()).second.arrow().arrow()).base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    HeapObject::ptr(script.arrow().arrow().arrow() as *const HeapObject),
                                    Script::get_name_or_source_url(script.arrow().arrow().arrow()).base.ptr(),
                                    SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as usize,
                                    SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as usize,
                                    0xcafe0004,
                                    Script::source(script.arrow().arrow().arrow()).base.base.ptr(),
                                    script_source.get() as usize,
                                    script_source_length,
                                    script_source.get().offset(SharedFunctionInfo::start_position(parse_info_sfi.arrow()) as isize) as usize,
                                    script_source.get().offset(SharedFunctionInfo::end_position(parse_info_sfi.arrow()) as isize) as usize,
                                    0xcafe0005,
                                    SharedFunctionInfo::name(parse_info_sfi.arrow()).base.base.ptr(),
                                    function_source.get() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length) as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length) as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = LocalIsolate::get_main_thread_isolate_unsafe(isolate);
                                let mode = StackTraceMode::DontIncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        vector::<usize, allocator<usize>>::index_mut(&raw mut data, 0),
                                        vector::<usize, allocator<usize>>::size(&raw const data)
                                    )
                                );
                                StackTraceFailureMessage::print(message);
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    let object = V8::get_current_platform();
                                    ((**(object as *const *const PlatformVtable)).dump_without_crashing)(object);
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *UnorderedMapScopeInfoHandle::index_copy_i32(
                                &raw mut scope_infos_to_reuse,
                                &raw const id,
                            ) = handle_local_isolate::<Tagged<ScopeInfo>, ScopeInfo>(scope_info, isolate);
                            if !ScopeInfo::has_outer_scope_info(scope_info.arrow()) {
                                break;
                            }
                            scope_info = ScopeInfo::outer_scope_info_2(scope_info.arrow());
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        Scope::allocate_scope_infos_recursively::<LocalIsolate>(
            scope as *mut Scope,
            isolate,
            outer_scope,
            &raw mut scope_infos_to_reuse,
        );
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if (*scope).base.scope_info.base.is_null() {
            (*scope).base.scope_info = ScopeInfo::create_local_isolate(
                isolate,
                Scope::zone(scope as *const Scope),
                scope as *mut Scope,
                MaybeDirectHandle::<ScopeInfo>::from_maybe_handle(outer_scope),
            );
        }
    }
}
