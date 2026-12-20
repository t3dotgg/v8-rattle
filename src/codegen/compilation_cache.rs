// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compilation-cache.cc, src/codegen/compilation-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::flags::Flags;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{LanguageMode, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, language_mode};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{
    TryCast_NativeContext_b6a4, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::compilation_cache_table::{
    CompilationCacheScriptLookupResult, CompilationCacheShape, CompilationCacheTable, InfoCellPair,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hash_table::{HashTable, HashTableBase, HashTableKey, internal_kMaxCapacity_4b0f4};
use crate::src::objects::heap_object::{IsNativeContext_Tagged_HeapObject, IsRegExpDataWrapper};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{FullObjectSlot, MemsetPointer};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;

/// Initial size of each compilation cache table allocated.
pub const kInitialCacheSize: i32 = 64;

impl CompilationCache {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).script_ = CompilationCacheScript::new(isolate);
        (*this).eval_global_ = CompilationCacheEval::new(isolate);
        (*this).eval_contextual_ = CompilationCacheEval::new(isolate);
        (*this).reg_exp_ = CompilationCacheRegExp::new(isolate);
        (*this).enabled_script_and_eval_ = true;
    }
}

impl CompilationCacheEvalOrScript {
    /// Allocates the table if it didn't yet exist.
    pub unsafe fn GetTable(this: *mut Self) -> Handle<CompilationCacheTable> {
        if IsUndefined((*this).table_) {
            return HashTable::<CompilationCacheTable, CompilationCacheShape>::New::<
                { internal_kMaxCapacity_4b0f4 },
                { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kEntrySize_faf8b },
                { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
            >(
                Self::isolate(this),
                kInitialCacheSize as u32,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        internal_handle_T_Isolate_ptr_72_3c72b::<CompilationCacheTable>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<CompilationCacheTable>(
                (*this).table_,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        )
    }
}

impl CompilationCacheRegExp {
    /// Gets the compilation cache tables for a specific generation. Allocates the
    /// table if it does not yet exist.
    pub unsafe fn GetTable(this: *mut Self, generation: i32) -> DirectHandle<CompilationCacheTable> {
        let result: DirectHandle<CompilationCacheTable>;
        if IsUndefined(*(&raw mut (*this).tables_ as *mut Tagged_Object).offset(generation as isize)) {
            result = DirectHandle::<CompilationCacheTable>::internal_new_T_674_f08ef(HashTable::<
                CompilationCacheTable,
                CompilationCacheShape,
            >::New::<
                { internal_kMaxCapacity_4b0f4 },
                { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kEntrySize_faf8b },
                { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
            >(
                Self::isolate(this),
                kInitialCacheSize as u32,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            Tagged_Object::op_assign(
                (&raw mut (*this).tables_ as *mut Tagged_Object).offset(generation as isize),
                result.internal_op_deref_const_6bcd5().base.base,
            );
        } else {
            let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<CompilationCacheTable>(
                *(&raw mut (*this).tables_ as *mut Tagged_Object).offset(generation as isize),
                SourceLocation::CurrentIfDebug(),
            );
            result =
                DirectHandle::<CompilationCacheTable>::internal_new_T_Isolate_ptr_439a9(table, Self::isolate(this));
        }
        result
    }

    /// Ages the sub-cache by evicting the oldest generation and creating a new
    /// young generation.
    pub unsafe fn Age(this: *mut Self) {
        const { assert!(Self::kGenerations > 1) };
        // Age the generations implicitly killing off the oldest.
        let mut i = Self::kGenerations - 1;
        while i > 0 {
            *(&raw mut (*this).tables_ as *mut Tagged_Object).offset(i as isize) =
                *(&raw mut (*this).tables_ as *mut Tagged_Object).offset(i.wrapping_sub(1) as isize);
            i = i.wrapping_sub(1);
        }
        // Set the first generation as unborn.
        Tagged_Object::op_assign(
            &raw mut (*this).tables_[0],
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
        );
    }
}

impl CompilationCacheScript {
    pub unsafe fn Age(this: *mut Self) {
        if IsUndefined((*this).base.table_) {
            return;
        }
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<CompilationCacheTable>(
            (*this).base.table_,
            SourceLocation::CurrentIfDebug(),
        );
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_ToKey_InternalIndex_Tagged_Object_ptr_e859f::<*mut HashTableKey, { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kEntrySize_faf8b }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kElementsStartIndex_ba28f }>(table.op_arrow() as *mut HashTable<CompilationCacheTable, CompilationCacheShape>, entry, &raw mut key) {
                    break 'next;
                }
                let value = CompilationCacheTable::PrimaryValueAt(table.op_arrow(), entry);
                if !IsUndefined(value) {
                    let info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    );
                    // Clear entries after Bytecode was flushed from SFI.
                    if !SharedFunctionInfo::HasBytecodeArray(info.op_arrow()) {
                        CompilationCacheTable::SetPrimaryValueAt(
                            table.op_arrow(),
                            entry,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(CompilationCacheEvalOrScript::isolate(
                                    this as *const CompilationCacheEvalOrScript,
                                ))
                                .undefined_value()
                                .base
                                .base
                                .base,
                            ),
                            SKIP_WRITE_BARRIER,
                        );
                    }
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }
}

impl CompilationCacheEval {
    pub unsafe fn Age(this: *mut Self) {
        if IsUndefined((*this).base.table_) {
            return;
        }
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<CompilationCacheTable>(
            (*this).base.table_,
            SourceLocation::CurrentIfDebug(),
        );
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_ToKey_InternalIndex_Tagged_Object_ptr_e859f::<*mut HashTableKey, { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kEntrySize_faf8b }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::internal_kElementsStartIndex_ba28f }>(table.op_arrow() as *mut HashTable<CompilationCacheTable, CompilationCacheShape>, entry, &raw mut key) {
                    break 'next;
                }
                // The ageing mechanism for eval caches.
                let info = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    CompilationCacheTable::PrimaryValueAt(table.op_arrow(), entry),
                    SourceLocation::CurrentIfDebug(),
                );
                // Clear entries after Bytecode was flushed from SFI.
                if !SharedFunctionInfo::HasBytecodeArray(info.op_arrow()) {
                    CompilationCacheTable::RemoveEntry(table.op_arrow(), entry);
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }
}

impl CompilationCacheEvalOrScript {
    /// GC support.
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kCompilationCache,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*this).table_ as *mut TaggedImpl<1, usize>,
            )),
        );
    }
}

impl CompilationCacheRegExp {
    /// GC support.
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kCompilationCache,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*this).tables_[0] as *mut TaggedImpl<1, usize>,
            )),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                (&raw mut (*this).tables_ as *mut Tagged_Object).offset(Self::kGenerations as isize)
                    as *mut TaggedImpl<1, usize>,
            )),
        );
    }
}

impl CompilationCacheEvalOrScript {
    /// Clears this sub-cache evicting all its content.
    pub unsafe fn Clear(this: *mut Self) {
        Tagged_Object::op_assign(
            &raw mut (*this).table_,
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
        );
    }
}

impl CompilationCacheRegExp {
    /// Clears this sub-cache evicting all its content.
    pub unsafe fn Clear(this: *mut Self) {
        MemsetPointer(
            FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut (*this).tables_ as *mut TaggedImpl<1, usize>),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
            ),
            Self::kGenerations as usize,
        );
    }
}

impl CompilationCacheEvalOrScript {
    /// Removes given shared function info from sub-cache.
    pub unsafe fn Remove(this: *mut Self, function_info: DirectHandle<SharedFunctionInfo>) {
        if IsUndefined((*this).table_) {
            return;
        }
        CompilationCacheTable::Remove(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<CompilationCacheTable>(
                (*this).table_,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_info.internal_op_deref_const_6bcd5().base.base),
        );
    }
}

impl CompilationCacheScript {
    pub unsafe fn Lookup(
        this: *mut Self,
        source: Handle<String_>,
        script_details: *const ScriptDetails,
    ) -> CompilationCacheScriptLookupResult {
        let table = DirectHandle::<CompilationCacheTable>::internal_new_T_674_f08ef(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        let result = CompilationCacheTable::LookupScript(
            table,
            source,
            script_details,
            CompilationCacheEvalOrScript::isolate(this as *const CompilationCacheEvalOrScript),
        );
        let mut script = DirectHandle::<Script>::new();
        if CompilationCacheScriptLookupResult::script(&raw const result)
            .internal_ToHandle_T_const_35_257d1(&raw mut script)
        {
            let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
            if CompilationCacheScriptLookupResult::toplevel_sfi(&raw const result)
                .internal_ToHandle_T_const_35_257d1(&raw mut sfi)
            {
                StatsCounter::Increment(
                    Counters::compilation_cache_hits(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                        this as *const CompilationCacheEvalOrScript,
                    ))),
                    1,
                );
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::CompilationCacheEvent(
                        Isolate::v8_file_logger(CompilationCacheEvalOrScript::isolate(
                            this as *const CompilationCacheEvalOrScript,
                        )),
                        c"hit".as_ptr(),
                        c"script".as_ptr(),
                        sfi.internal_op_deref_const_6bcd5(),
                    );
                }
            } else {
                StatsCounter::Increment(
                    Counters::compilation_cache_partial_hits(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                        this as *const CompilationCacheEvalOrScript,
                    ))),
                    1,
                );
            }
        } else {
            StatsCounter::Increment(
                Counters::compilation_cache_misses(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                    this as *const CompilationCacheEvalOrScript,
                ))),
                1,
            );
        }
        result
    }

    pub unsafe fn Put(this: *mut Self, source: Handle<String_>, function_info: DirectHandle<SharedFunctionInfo>) {
        let table = CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript);
        Tagged_Object::op_assign(
            &raw mut (*this).base.table_,
            CompilationCacheTable::PutScript(
                table,
                source,
                MaybeHandle::<FixedArray>::new_NullMaybeHandleType(kNullMaybeHandle),
                function_info,
                CompilationCacheEvalOrScript::isolate(this as *const CompilationCacheEvalOrScript),
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        );
    }
}

impl CompilationCacheEval {
    pub unsafe fn UpdateEval(
        this: *mut Self,
        source: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let table = DirectHandle::<CompilationCacheTable>::internal_new_T_674_f08ef(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        CompilationCacheTable::UpdateEval(table, source, outer_info, js_function, language_mode, position);
    }

    pub unsafe fn Lookup(
        this: *mut Self,
        source: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        native_context: DirectHandle<NativeContext>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let table = DirectHandle::<CompilationCacheTable>::internal_new_T_674_f08ef(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        let result =
            CompilationCacheTable::LookupEval(table, source, outer_info, native_context, language_mode, position);
        if InfoCellPair::has_shared(&raw const result) {
            StatsCounter::Increment(
                Counters::compilation_cache_hits(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                    this as *const CompilationCacheEvalOrScript,
                ))),
                1,
            );
        } else {
            StatsCounter::Increment(
                Counters::compilation_cache_misses(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                    this as *const CompilationCacheEvalOrScript,
                ))),
                1,
            );
        }
        result
    }

    pub unsafe fn Put(
        this: *mut Self,
        source: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) {
        let table = DirectHandle::<CompilationCacheTable>::internal_new_T_674_f08ef(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        Tagged_Object::op_assign(
            &raw mut (*this).base.table_,
            CompilationCacheTable::PutEval(table, source, outer_info, js_function, position)
                .internal_op_deref_const_6bcd5()
                .base
                .base,
        );
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn Lookup(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        flags: Flags<u32>,
    ) -> MaybeDirectHandle<RegExpData> {
        let mut scope = HandleScope::new(Self::isolate(this));
        let _scope = rt::guard(&raw mut scope);
        // Make sure not to leak the table into the surrounding handle
        // scope. Otherwise, we risk keeping old tables around even after
        // having cleared the cache.
        let mut result = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        );
        let mut generation: i32 = 0;
        while generation < Self::kGenerations {
            let table = Self::GetTable(this, generation);
            result = CompilationCacheTable::LookupRegExp(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                original_source,
                flags,
            );
            if IsRegExpDataWrapper(result.internal_op_deref_const_1a7e3()) {
                break;
            }
            generation = generation.wrapping_add(1);
        }
        if IsRegExpDataWrapper(result.internal_op_deref_const_1a7e3()) {
            let data = Handle::<RegExpData>::internal_new_T_Isolate_ptr_8d6f3(
                RegExpDataWrapper::data(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, RegExpDataWrapper>(
                        result,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::isolate(this)),
                ),
                Self::isolate(this),
            );
            if generation != 0 {
                Self::Put(this, original_source, flags, DirectHandle::<RegExpData>::internal_new_T_674_f08ef(data));
            }
            StatsCounter::Increment(Counters::compilation_cache_hits(Isolate::counters(Self::isolate(this))), 1);
            MaybeDirectHandle::<RegExpData>::new_T_263::<RegExpData>(
                HandleScope::internal_CloseAndEscape_T_254_d0f9d::<RegExpData>(&raw mut scope, data),
            )
        } else {
            StatsCounter::Increment(Counters::compilation_cache_misses(Isolate::counters(Self::isolate(this))), 1);
            MaybeDirectHandle::<RegExpData>::new()
        }
    }

    pub unsafe fn Put(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        flags: Flags<u32>,
        data: DirectHandle<RegExpData>,
    ) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let table = Self::GetTable(this, 0);
        Tagged_Object::op_assign(
            &raw mut (*this).tables_[0],
            CompilationCacheTable::PutRegExp(Self::isolate(this), table, original_source, flags, data)
                .internal_op_deref_const_6bcd5()
                .base
                .base,
        );
    }
}

impl CompilationCache {
    /// Remove given shared function info from all caches.
    pub unsafe fn Remove(this: *mut Self, function_info: DirectHandle<SharedFunctionInfo>) {
        if !Self::IsEnabledScriptAndEval(this) {
            return;
        }
        CompilationCacheEvalOrScript::Remove(&raw mut (*this).eval_global_.base, function_info);
        CompilationCacheEvalOrScript::Remove(&raw mut (*this).eval_contextual_.base, function_info);
        CompilationCacheEvalOrScript::Remove(&raw mut (*this).script_.base, function_info);
    }

    /// Finds the Script and root SharedFunctionInfo for a script source string.
    /// Returns empty handles if the cache doesn't contain a script for the given
    /// source string with the right origin.
    pub unsafe fn LookupScript(
        this: *mut Self,
        source: Handle<String_>,
        script_details: *const ScriptDetails,
        language_mode: LanguageMode,
    ) -> CompilationCacheScriptLookupResult {
        if !Self::IsEnabledScript(this, language_mode) {
            return CompilationCacheScriptLookupResult::new();
        }
        CompilationCacheScript::Lookup(&raw mut (*this).script_, source, script_details)
    }

    pub unsafe fn UpdateEval(
        this: *mut Self,
        source: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        if IsNativeContext_Tagged_HeapObject(
            JSFunction::context(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            CompilationCacheEval::UpdateEval(
                &raw mut (*this).eval_global_,
                source,
                outer_info,
                js_function,
                language_mode,
                position,
            );
        } else {
            CompilationCacheEval::UpdateEval(
                &raw mut (*this).eval_contextual_,
                source,
                outer_info,
                js_function,
                language_mode,
                position,
            );
        }
    }

    /// Finds the shared function info for a source string for eval in a
    /// given context.  Returns an empty handle if the cache doesn't
    /// contain a script for the given source string.
    pub unsafe fn LookupEval(
        this: *mut Self,
        source: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let mut result = InfoCellPair::new();
        if !Self::IsEnabledScriptAndEval(this) {
            return result;
        }
        let mut maybe_native_context = DirectHandle::<NativeContext>::new();
        let cache_type: *const i8;
        if TryCast_NativeContext_b6a4(context, &raw mut maybe_native_context) {
            result = CompilationCacheEval::Lookup(
                &raw mut (*this).eval_global_,
                source,
                outer_info,
                maybe_native_context,
                language_mode,
                position,
            );
            cache_type = c"eval-global".as_ptr();
        } else {
            let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
                Context::native_context(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                Self::isolate(this),
            );
            result = CompilationCacheEval::Lookup(
                &raw mut (*this).eval_contextual_,
                source,
                outer_info,
                native_context,
                language_mode,
                position,
            );
            cache_type = c"eval-contextual".as_ptr();
        }
        if InfoCellPair::has_shared(&raw const result) {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::CompilationCacheEvent(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    c"hit".as_ptr(),
                    cache_type,
                    InfoCellPair::shared(&raw const result),
                );
            }
        }
        result
    }

    /// Returns the regexp data associated with the given regexp if it
    /// is in cache, otherwise an empty handle.
    pub unsafe fn LookupRegExp(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        flags: Flags<u32>,
    ) -> MaybeDirectHandle<RegExpData> {
        CompilationCacheRegExp::Lookup(&raw mut (*this).reg_exp_, original_source, flags)
    }

    /// Associate the (source, kind) pair to the shared function
    /// info. This may overwrite an existing mapping.
    pub unsafe fn PutScript(
        this: *mut Self,
        source: Handle<String_>,
        language_mode: LanguageMode,
        function_info: DirectHandle<SharedFunctionInfo>,
    ) {
        if !Self::IsEnabledScript(this, language_mode) {
            return;
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::CompilationCacheEvent(
                Isolate::v8_file_logger(Self::isolate(this)),
                c"put".as_ptr(),
                c"script".as_ptr(),
                function_info.internal_op_deref_const_6bcd5(),
            );
        }
        CompilationCacheScript::Put(&raw mut (*this).script_, source, function_info);
    }

    /// Associate the (source, context->closure()->shared(), kind) triple
    /// with the shared function info. This may overwrite an existing mapping.
    pub unsafe fn PutEval(
        this: *mut Self,
        source: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) {
        if !Self::IsEnabledScriptAndEval(this) {
            return;
        }
        let cache_type: *const i8 = if IsNativeContext_Tagged_HeapObject(
            JSFunction::context(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            CompilationCacheEval::Put(&raw mut (*this).eval_global_, source, outer_info, js_function, position);
            c"eval-global".as_ptr()
        } else {
            CompilationCacheEval::Put(&raw mut (*this).eval_contextual_, source, outer_info, js_function, position);
            c"eval-contextual".as_ptr()
        };
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::CompilationCacheEvent(
                Isolate::v8_file_logger(Self::isolate(this)),
                c"put".as_ptr(),
                cache_type,
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
    }

    /// Associate the (source, flags) pair to the given regexp data.
    /// This may overwrite an existing mapping.
    pub unsafe fn PutRegExp(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        flags: Flags<u32>,
        data: DirectHandle<RegExpData>,
    ) {
        CompilationCacheRegExp::Put(&raw mut (*this).reg_exp_, original_source, flags, data);
    }

    /// Clear the cache - also used to initialize the cache at startup.
    pub unsafe fn Clear(this: *mut Self) {
        CompilationCacheEvalOrScript::Clear(&raw mut (*this).script_.base);
        CompilationCacheEvalOrScript::Clear(&raw mut (*this).eval_global_.base);
        CompilationCacheEvalOrScript::Clear(&raw mut (*this).eval_contextual_.base);
        CompilationCacheRegExp::Clear(&raw mut (*this).reg_exp_);
    }

    /// GC support.
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        CompilationCacheEvalOrScript::Iterate(&raw mut (*this).script_.base, v);
        CompilationCacheEvalOrScript::Iterate(&raw mut (*this).eval_global_.base, v);
        CompilationCacheEvalOrScript::Iterate(&raw mut (*this).eval_contextual_.base, v);
        CompilationCacheRegExp::Iterate(&raw mut (*this).reg_exp_, v);
    }

    /// Notify the cache that a mark-sweep garbage collection is about to
    /// take place. This is used to retire entries from the cache to
    /// avoid keeping them alive too long without using them.
    pub unsafe fn MarkCompactPrologue(this: *mut Self) {
        // Drop SFI entries with flushed bytecode.
        CompilationCacheScript::Age(&raw mut (*this).script_);
        CompilationCacheEval::Age(&raw mut (*this).eval_global_);
        CompilationCacheEval::Age(&raw mut (*this).eval_contextual_);
        // Drop entries in oldest generation.
        CompilationCacheRegExp::Age(&raw mut (*this).reg_exp_);
    }

    /// Enable/disable compilation cache. Used by debugger to disable compilation
    /// cache during debugging so that eval and new scripts are always compiled.
    /// TODO(bmeurer, chromium:992277): The RegExp cache cannot be enabled and/or
    /// disabled, since it doesn't affect debugging. However ideally the other
    /// caches should also be always on, even in the presence of the debugger,
    /// but at this point there are too many unclear invariants, and so I decided
    /// to just fix the pressing performance problem for RegExp individually first.
    pub unsafe fn EnableScriptAndEval(this: *mut Self) { (*this).enabled_script_and_eval_ = true; }

    pub unsafe fn DisableScriptAndEval(this: *mut Self) {
        (*this).enabled_script_and_eval_ = false;
        Self::Clear(this);
    }
}

/// The compilation cache consists of several sub-caches: one each for evals and
/// scripts, which use this class as a base class, and a separate generational
/// sub-cache for RegExps. Since the same source code string has different
/// compiled code for scripts and evals, we use separate sub-caches for different
/// compilation modes, to avoid retrieving the wrong result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheEvalOrScript {
    pub isolate_: *mut Isolate,
    pub table_: Tagged_Object,
}

impl CompilationCacheEvalOrScript {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate_: isolate, table_: Tagged_Object::new() } }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

/// Sub-cache for scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheScript {
    pub base: CompilationCacheEvalOrScript,
}

impl CompilationCacheScript {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { base: CompilationCacheEvalOrScript::new(isolate) } }
}

/// Sub-cache for eval scripts. Two caches for eval are used. One for eval calls
/// in native contexts and one for eval calls in other contexts. The cache
/// considers the following pieces of information when checking for matching
/// entries:
/// 1. The source string.
/// 2. The shared function info of the calling function.
/// 3. Whether the source should be compiled as strict code or as sloppy code.
///    Note: Currently there are clients of CompileEval that always compile
///    sloppy code even if the calling function is a strict mode function.
///    More specifically these are the CompileString, DebugEvaluate and
///    DebugEvaluateGlobal runtime functions.
/// 4. The start position of the calling scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheEval {
    pub base: CompilationCacheEvalOrScript,
}

impl CompilationCacheEval {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { base: CompilationCacheEvalOrScript::new(isolate) } }
}

/// Sub-cache for regular expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheRegExp {
    pub isolate_: *mut Isolate,
    /// One for each generation.
    pub tables_: [Tagged_Object; CompilationCacheRegExp::kGenerations as usize],
}

impl CompilationCacheRegExp {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate_: isolate,
            tables_: {
                let mut v_1 = rt::room!([Tagged_Object; 2]);
                rt::construct_array(&raw mut v_1 as *mut Tagged_Object, rt::len(&raw const v_1), |e_2| {
                    *e_2 = Tagged_Object::new()
                });
                v_1
            },
        }
    }

    /// The number of generations for the RegExp sub cache.
    pub const kGenerations: i32 = 2;

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

/// The compilation cache keeps shared function infos for compiled
/// scripts and evals. The shared function infos are looked up using
/// the source string as the key. For regular expressions the
/// compilation data is cached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCache {
    pub isolate_: *mut Isolate,
    pub script_: CompilationCacheScript,
    pub eval_global_: CompilationCacheEval,
    pub eval_contextual_: CompilationCacheEval,
    pub reg_exp_: CompilationCacheRegExp,
    /// Current enable state of the compilation cache for scripts and eval.
    pub enabled_script_and_eval_: bool,
}

impl CompilationCache {
    #[inline]
    pub unsafe fn IsEnabledScriptAndEval(this: *const Self) -> bool {
        (*v8_flags.p()).compilation_cache.to_bool() && (*this).enabled_script_and_eval_
    }

    #[inline]
    pub unsafe fn IsEnabledScript(this: *mut Self, language_mode: LanguageMode) -> bool {
        // Tests can change v8_flags.use_strict at runtime. The compilation cache
        // only contains scripts which were compiled with the default language mode.
        Self::IsEnabledScriptAndEval(this) && language_mode == language_mode::kSloppy
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}
