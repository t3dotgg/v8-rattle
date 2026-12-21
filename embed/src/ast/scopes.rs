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
        parse_info: Ptr<ParseInfo>,
        script: DirectHandle<Script>,
        isolate: Ptr<Isolate>,
    ) {
        let scope = parse_info.literal().scope();
        // No one else should have allocated a scope info for this scope yet.
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !scope.outer_scope.is_null() {
            let outer = scope.get_outer_scope_with_context();
            if !outer.is_null() {
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle(outer.scope_info);
                check!(!outer_scope.to_handle_checked().is_empty(), c"!outer_scope.ToHandleChecked()->IsEmpty()");
            }
        }
        let infos = script.infos();
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *Ptr::to(&mut infos.ulength()).value_move() != 0 {
            let parse_info_sfi = parse_info.literal().shared_function_info().deref();
            let outer: Tagged<ScopeInfo> = if parse_info_sfi.has_outer_scope_info() {
                parse_info_sfi.get_outer_scope_info()
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = parse_info.literal().function_literal_id();
            while i <= parse_info.max_info_id() {
                'next: {
                    let maybe_info = infos.get_with_acquire_load_tag(i as u32, ACQUIRE_LOAD);
                    if maybe_info.is_weak_weak() {
                        let info = TaggedObject::from_tagged_impl(maybe_info.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            Object,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(info)
                        {
                            let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(info);
                            if sfi.has_scope_info() {
                                sfi.scope_info()
                            } else if sfi.has_outer_scope_info() {
                                sfi.get_outer_scope_info()
                            } else {
                                break 'next;
                            }
                        } else {
                            cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(info)
                        };
                        loop {
                            if scope_info.base.base.eq(outer.base.base) {
                                break;
                            }
                            let id = scope_info.unique_id_in_script();
                            let it = scope_infos_to_reuse.find_mut_2(id.p());
                            if !eq(it, scope_infos_to_reuse.end_mut()) {
                                if it.second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes =
                                    it.second.arrow().arrow().equals(scope_info, last_checked_field_index.p());
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_name_or_url = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(script.get_name_or_source_url()) {
                                    script_name_or_url.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Object, _, Tagged<String>>(script.get_name_or_source_url())
                                                .to_c_string(script_name_or_url_length.p()),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_source_length: usize = 0;
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    function_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(script.source().base) {
                                    script_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string(script_source_length.p()),
                                        )
                                        .0,
                                    ));
                                    function_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string_u32(
                                                parse_info_sfi.start_position() as u32,
                                                parse_info_sfi
                                                    .end_position()
                                                    .wrapping_sub(parse_info_sfi.start_position())
                                                    as u32,
                                                function_source_length.p(),
                                            ),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::from_initializer_list(initializer_list::of(&[
                                    scope_info.ptr(),
                                    it.second.ptr(),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    parse_info.literal().function_literal_id() as usize,
                                    parse_info.max_info_id() as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.ptr(),
                                    id as usize,
                                    if outer_scope.is_null() { 0 } else { outer_scope.to_handle_checked().ptr() },
                                    0xcafe0002,
                                    if scope_info.has_outer_scope_info() { scope_info.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    if it.second.has_outer_scope_info() { it.second.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    script.ptr(),
                                    script.get_name_or_source_url().ptr(),
                                    parse_info_sfi.start_position() as usize,
                                    parse_info_sfi.end_position() as usize,
                                    0xcafe0004,
                                    script.source().base.base.ptr(),
                                    script_source.get().raw() as usize,
                                    script_source_length,
                                    script_source.get().offset(parse_info_sfi.start_position() as isize).raw() as usize,
                                    script_source.get().offset(parse_info_sfi.end_position() as isize).raw() as usize,
                                    0xcafe0005,
                                    parse_info_sfi.name().base.base.ptr(),
                                    function_source.get().raw() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length).raw() as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get().raw() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length).raw() as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = isolate.get_main_thread_isolate_unsafe();
                                let mode = StackTraceMode::IncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        data.index_mut(0),
                                        data.size()
                                    )
                                );
                                message.print();
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    let object = V8::get_current_platform();
                                    ((*object.cast::<Ptr<PlatformVtable>>()).dump_without_crashing)(object.raw());
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *scope_infos_to_reuse.index_copy_2(id.p()).m() = handle(scope_info, isolate);
                            if !scope_info.has_outer_scope_info() {
                                break;
                            }
                            scope_info = scope_info.outer_scope_info_2();
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        scope.allocate_scope_infos_recursively::<Isolate>(isolate, outer_scope, scope_infos_to_reuse.p());
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if scope.scope_info.base.is_null() {
            scope.m().scope_info = ScopeInfo::create_isolate(
                isolate,
                scope.zone(),
                scope.cast(),
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
    }

    pub unsafe fn allocate_scope_infos_local_isolate(
        parse_info: Ptr<ParseInfo>,
        script: DirectHandle<Script>,
        isolate: Ptr<LocalIsolate>,
    ) {
        let scope = parse_info.literal().scope();
        // No one else should have allocated a scope info for this scope yet.
        let mut outer_scope = MaybeHandle::<ScopeInfo>::new();
        if !scope.outer_scope.is_null() {
            let outer = scope.get_outer_scope_with_context();
            if !outer.is_null() {
                outer_scope = MaybeHandle::<ScopeInfo>::from_handle(outer.scope_info);
                check!(!outer_scope.to_handle_checked().is_empty(), c"!outer_scope.ToHandleChecked()->IsEmpty()");
            }
        }
        let infos = script.infos();
        rt::scoped!(UnorderedMapScopeInfoHandle, scope_infos_to_reuse = UnorderedMapScopeInfoHandle::new());
        if *Ptr::to(&mut infos.ulength()).value_move() != 0 {
            let parse_info_sfi = parse_info.literal().shared_function_info().deref();
            let outer: Tagged<ScopeInfo> = if parse_info_sfi.has_outer_scope_info() {
                parse_info_sfi.get_outer_scope_info()
            } else {
                <Tagged<ScopeInfo>>::new()
            };
            // Look at all inner functions whether they have scope infos that we should
            // reuse. Also look at the compiled function itself, and reuse its function
            // scope info if it exists.
            let mut i = parse_info.literal().function_literal_id();
            while i <= parse_info.max_info_id() {
                'next: {
                    let maybe_info = infos.get_with_acquire_load_tag(i as u32, ACQUIRE_LOAD);
                    if maybe_info.is_weak_weak() {
                        let info = TaggedObject::from_tagged_impl(maybe_info.get_heap_object_assume_weak_weak().base);
                        let mut scope_info: Tagged<ScopeInfo> = if is::<
                            Object,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(info)
                        {
                            let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(info);
                            if sfi.has_scope_info() {
                                sfi.scope_info()
                            } else if sfi.has_outer_scope_info() {
                                sfi.get_outer_scope_info()
                            } else {
                                break 'next;
                            }
                        } else {
                            cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(info)
                        };
                        loop {
                            if scope_info.base.base.eq(outer.base.base) {
                                break;
                            }
                            let id = scope_info.unique_id_in_script();
                            let it = scope_infos_to_reuse.find_mut_2(id.p());
                            if !eq(it, scope_infos_to_reuse.end_mut()) {
                                if it.second.deref().base.base.eq(scope_info.base.base) {
                                    break;
                                }
                                // TODO(crbug.com/401059828): remove once crashes are gone.
                                let mut last_checked_field_index: i32 = 0;
                                let equal_scopes =
                                    it.second.arrow().arrow().equals(scope_info, last_checked_field_index.p());
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_name_or_url = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_name_or_url_length: usize = 0;
                                if is_string(script.get_name_or_source_url()) {
                                    script_name_or_url.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Object, _, Tagged<String>>(script.get_name_or_source_url())
                                                .to_c_string(script_name_or_url_length.p()),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    script_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut script_source_length: usize = 0;
                                rt::scoped!(
                                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                                    function_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
                                );
                                let mut function_source_length: usize = 0;
                                if is_string_heap_object(script.source().base) {
                                    script_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string(script_source_length.p()),
                                        )
                                        .0,
                                    ));
                                    function_source.assign_move(Ptr::to(
                                        &mut rt::scoped(
                                            cast::<String, Union<String, Undefined>, _, Tagged<String>>(
                                                script.source(),
                                            )
                                            .to_c_string_u32(
                                                parse_info_sfi.start_position() as u32,
                                                parse_info_sfi
                                                    .end_position()
                                                    .wrapping_sub(parse_info_sfi.start_position())
                                                    as u32,
                                                function_source_length.p(),
                                            ),
                                        )
                                        .0,
                                    ));
                                }
                                rt::scoped!(vector<usize, allocator<usize>>, data = vector::from_initializer_list(initializer_list::of(&[
                                    scope_info.ptr(),
                                    it.second.ptr(),
                                    equal_scopes as usize,
                                    last_checked_field_index as usize,
                                    parse_info_sfi.base.base.ptr(),
                                    outer.base.base.ptr(),
                                    0xcafe0000,
                                    infos.base.base.ptr(),
                                    parse_info.literal().function_literal_id() as usize,
                                    parse_info.max_info_id() as usize,
                                    i as usize,
                                    0xcafe0001,
                                    info.ptr(),
                                    id as usize,
                                    if outer_scope.is_null() { 0 } else { outer_scope.to_handle_checked().ptr() },
                                    0xcafe0002,
                                    if scope_info.has_outer_scope_info() { scope_info.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    if it.second.has_outer_scope_info() { it.second.outer_scope_info_2().base.base.ptr() } else { 0 },
                                    0xcafe0003,
                                    script.ptr(),
                                    script.get_name_or_source_url().ptr(),
                                    parse_info_sfi.start_position() as usize,
                                    parse_info_sfi.end_position() as usize,
                                    0xcafe0004,
                                    script.source().base.base.ptr(),
                                    script_source.get().raw() as usize,
                                    script_source_length,
                                    script_source.get().offset(parse_info_sfi.start_position() as isize).raw() as usize,
                                    script_source.get().offset(parse_info_sfi.end_position() as isize).raw() as usize,
                                    0xcafe0005,
                                    parse_info_sfi.name().base.base.ptr(),
                                    function_source.get().raw() as usize,
                                    function_source_length,
                                    function_source.get().add(function_source_length).raw() as usize,
                                    0xcafe0006,
                                    script_name_or_url_length,
                                    script_name_or_url.get().raw() as usize,
                                    script_name_or_url.get().add(script_name_or_url_length).raw() as usize,
                                    0xcafeffff,
                                ])));
                                let main_thread_isolate = isolate.get_main_thread_isolate_unsafe();
                                let mode = StackTraceMode::DontIncludeStackTrace;
                                rt::local!(
                                    message = StackTraceFailureMessage::construct_usize(
                                        main_thread_isolate,
                                        mode,
                                        data.index_mut(0),
                                        data.size()
                                    )
                                );
                                message.print();
                                if equal_scopes {
                                    // Proceed execution if the scopes are structurally equal.
                                    // isolate->push_stack_trace_and_continue(...);
                                    let object = V8::get_current_platform();
                                    ((*object.cast::<Ptr<PlatformVtable>>()).dump_without_crashing)(object.raw());
                                    break;
                                }
                                // The scopes are different, stop here.
                                // isolate->push_stack_trace_and_die(...);
                                OS::abort();
                            }
                            *scope_infos_to_reuse.index_copy_2(id.p()).m() = handle_local_isolate(scope_info, isolate);
                            if !scope_info.has_outer_scope_info() {
                                break;
                            }
                            scope_info = scope_info.outer_scope_info_2();
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        scope.allocate_scope_infos_recursively::<LocalIsolate>(isolate, outer_scope, scope_infos_to_reuse.p());
        // The debugger expects all shared function infos to contain a scope info.
        // Since the top-most scope will end up in a shared function info, make sure
        // it has one, even if it doesn't need a scope info.
        // TODO(yangguo): Remove this requirement.
        if scope.scope_info.base.is_null() {
            scope.m().scope_info = ScopeInfo::create_local_isolate(
                isolate,
                scope.zone(),
                scope.cast(),
                MaybeDirectHandle::from_maybe_handle(outer_scope),
            );
        }
    }
}
