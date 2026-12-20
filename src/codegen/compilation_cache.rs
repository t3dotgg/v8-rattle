// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compilation-cache.cc, src/codegen/compilation-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{LanguageMode, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, language_mode};
use crate::src::copies::base::flags::base_Flags_Flag_u32_bca5a;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_CompilationCacheTable, DirectHandle_Context, DirectHandle_JSFunction, DirectHandle_NativeContext,
    DirectHandle_Object, DirectHandle_RegExpData, DirectHandle_Script, DirectHandle_SharedFunctionInfo,
    DirectHandle_String_, HandleScope, Handle_CompilationCacheTable, Handle_RegExpData, Handle_String_,
    handle_CompilationCacheTable,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_RegExpData, MaybeHandle_FixedArray, kNullMaybeHandle};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{
    Cast_0224, Cast_3b62, Cast_SharedFunctionInfo_Object_Tagged, TryCast_NativeContext_b6a4,
};
use crate::src::objects::compilation_cache_table::{
    CompilationCacheScriptLookupResult, CompilationCacheTable, InfoCellPair,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::hash_table::{HashTableBase, HashTable_88c7};
use crate::src::objects::heap_object::{IsNativeContext_Tagged_HeapObject, IsRegExpDataWrapper};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::RegExpDataWrapper;
use crate::src::objects::objects::SKIP_WRITE_BARRIER;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{FullObjectSlot, MemsetPointer};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;

// Initial size of each compilation cache table allocated.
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
    pub unsafe fn GetTable(this: *mut Self) -> Handle_CompilationCacheTable {
        if IsUndefined((*this).table_) {
            return HashTable_88c7::New_Isolate(
                Self::isolate(this),
                kInitialCacheSize as u32,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        handle_CompilationCacheTable(Cast_3b62((*this).table_, SourceLocation::CurrentIfDebug()), Self::isolate(this))
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn GetTable(this: *mut Self, generation: i32) -> DirectHandle_CompilationCacheTable {
        let mut result = DirectHandle_CompilationCacheTable::new();
        if IsUndefined(*(&raw mut (*this).tables_ as *mut Tagged_Object).offset(generation as isize)) {
            result = DirectHandle_CompilationCacheTable::new_CompilationCacheTable(HashTable_88c7::New_Isolate(
                Self::isolate(this),
                kInitialCacheSize as u32,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            Tagged_Object::op_assign(
                (&raw mut (*this).tables_ as *mut Tagged_Object).offset(generation as isize),
                result.op_deref().base.base,
            );
        } else {
            let table = Cast_3b62(
                *(&raw mut (*this).tables_ as *mut Tagged_Object).offset(generation as isize),
                SourceLocation::CurrentIfDebug(),
            );
            result = DirectHandle_CompilationCacheTable::new_Tagged_CompilationCacheTable(table, Self::isolate(this));
        }
        result
    }

    pub unsafe fn Age(this: *mut Self) {
        // Age the generations implicitly killing off the oldest.
        let mut i: i32 = Self::kGenerations - 1;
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
        let table = Cast_3b62((*this).base.table_, SourceLocation::CurrentIfDebug());
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable_88c7::ToKey(table.op_arrow() as *mut HashTable_88c7, entry, &raw mut key) {
                    break 'next;
                }
                let value = CompilationCacheTable::PrimaryValueAt(table.op_arrow(), entry);
                if !IsUndefined(value) {
                    let info = Cast_SharedFunctionInfo_Object_Tagged(value, SourceLocation::CurrentIfDebug());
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
        let table = Cast_3b62((*this).base.table_, SourceLocation::CurrentIfDebug());
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable_88c7::ToKey(table.op_arrow() as *mut HashTable_88c7, entry, &raw mut key) {
                    break 'next;
                }
                // The ageing mechanism for eval caches.
                let info = Cast_SharedFunctionInfo_Object_Tagged(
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
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kCompilationCache,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*this).table_ as *mut TaggedImpl_1_usize,
            )),
        );
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kCompilationCache,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut (*this).tables_[0] as *mut TaggedImpl_1_usize,
            )),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                (&raw mut (*this).tables_ as *mut Tagged_Object).offset(Self::kGenerations as isize)
                    as *mut TaggedImpl_1_usize,
            )),
        );
    }
}

impl CompilationCacheEvalOrScript {
    pub unsafe fn Clear(this: *mut Self) {
        Tagged_Object::op_assign(
            &raw mut (*this).table_,
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
        );
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn Clear(this: *mut Self) {
        MemsetPointer(
            FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut (*this).tables_ as *mut TaggedImpl_1_usize),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
            ),
            Self::kGenerations as usize,
        );
    }
}

impl CompilationCacheEvalOrScript {
    pub unsafe fn Remove(this: *mut Self, function_info: DirectHandle_SharedFunctionInfo) {
        if IsUndefined((*this).table_) {
            return;
        }
        CompilationCacheTable::Remove(
            Cast_3b62((*this).table_, SourceLocation::CurrentIfDebug()).op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_info.op_deref().base.base),
        );
    }
}

impl CompilationCacheScript {
    pub unsafe fn Lookup(
        this: *mut Self,
        source: Handle_String_,
        script_details: *const ScriptDetails,
    ) -> CompilationCacheScriptLookupResult {
        let table = DirectHandle_CompilationCacheTable::new_CompilationCacheTable(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        let result = CompilationCacheTable::LookupScript(
            table,
            source,
            script_details,
            CompilationCacheEvalOrScript::isolate(this as *const CompilationCacheEvalOrScript),
        );
        let mut script = DirectHandle_Script::new();
        if CompilationCacheScriptLookupResult::script(&raw const result)
            .ToHandle_Script_DirectHandle_Script_ptr(&raw mut script)
        {
            let mut sfi = DirectHandle_SharedFunctionInfo::new();
            if CompilationCacheScriptLookupResult::toplevel_sfi(&raw const result)
                .ToHandle_SharedFunctionInfo_DirectHandle_SharedFunctionInfo_ptr(&raw mut sfi)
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
                        sfi.op_deref(),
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

    pub unsafe fn Put(this: *mut Self, source: Handle_String_, function_info: DirectHandle_SharedFunctionInfo) {
        let table = CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript);
        Tagged_Object::op_assign(
            &raw mut (*this).base.table_,
            CompilationCacheTable::PutScript(
                table,
                source,
                MaybeHandle_FixedArray::new_NullMaybeHandleType(kNullMaybeHandle),
                function_info,
                CompilationCacheEvalOrScript::isolate(this as *const CompilationCacheEvalOrScript),
            )
            .op_deref()
            .base
            .base,
        );
    }
}

impl CompilationCacheEval {
    pub unsafe fn UpdateEval(
        this: *mut Self,
        source: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        js_function: DirectHandle_JSFunction,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let table = DirectHandle_CompilationCacheTable::new_CompilationCacheTable(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        CompilationCacheTable::UpdateEval(table, source, outer_info, js_function, language_mode, position);
    }

    pub unsafe fn Lookup(
        this: *mut Self,
        source: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        native_context: DirectHandle_NativeContext,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let mut result = InfoCellPair::new();
        let table = DirectHandle_CompilationCacheTable::new_CompilationCacheTable(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        result = CompilationCacheTable::LookupEval(table, source, outer_info, native_context, language_mode, position);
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
        source: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        js_function: DirectHandle_JSFunction,
        position: i32,
    ) {
        let table = DirectHandle_CompilationCacheTable::new_CompilationCacheTable(
            CompilationCacheEvalOrScript::GetTable(this as *mut CompilationCacheEvalOrScript),
        );
        Tagged_Object::op_assign(
            &raw mut (*this).base.table_,
            CompilationCacheTable::PutEval(table, source, outer_info, js_function, position).op_deref().base.base,
        );
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn Lookup(
        this: *mut Self,
        original_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
    ) -> MaybeDirectHandle_RegExpData {
        let mut scope = HandleScope::new(Self::isolate(this));
        let _scope = rt::guard(&raw mut scope);
        // Make sure not to leak the table into the surrounding handle
        // scope. Otherwise, we risk keeping old tables around even after
        // having cleared the cache.
        let mut result = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            Self::isolate(this),
        )
            as *mut FactoryBase_Factory));
        let mut generation: i32 = 0;
        while generation < Self::kGenerations {
            let table = Self::GetTable(this, generation);
            result =
                CompilationCacheTable::LookupRegExp(table.op_arrow().op_arrow().op_arrow(), original_source, flags);
            if IsRegExpDataWrapper(result.op_deref()) {
                break;
            }
            generation = generation.wrapping_add(1);
        }
        if IsRegExpDataWrapper(result.op_deref()) {
            let data = Handle_RegExpData::new_Tagged_RegExpData(
                RegExpDataWrapper::data(
                    Cast_0224(result, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::isolate(this)),
                ),
                Self::isolate(this),
            );
            if generation != 0 {
                Self::Put(this, original_source, flags, DirectHandle_RegExpData::new_RegExpData(data));
            }
            StatsCounter::Increment(Counters::compilation_cache_hits(Isolate::counters(Self::isolate(this))), 1);
            MaybeDirectHandle_RegExpData::new_RegExpData(HandleScope::CloseAndEscape_RegExpData_Handle(
                &raw mut scope,
                data,
            ))
        } else {
            StatsCounter::Increment(Counters::compilation_cache_misses(Isolate::counters(Self::isolate(this))), 1);
            MaybeDirectHandle_RegExpData::new()
        }
    }

    pub unsafe fn Put(
        this: *mut Self,
        original_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        data: DirectHandle_RegExpData,
    ) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let table = Self::GetTable(this, 0);
        Tagged_Object::op_assign(
            &raw mut (*this).tables_[0],
            CompilationCacheTable::PutRegExp(Self::isolate(this), table, original_source, flags, data)
                .op_deref()
                .base
                .base,
        );
    }
}

impl CompilationCache {
    pub unsafe fn Remove(this: *mut Self, function_info: DirectHandle_SharedFunctionInfo) {
        if !Self::IsEnabledScriptAndEval(this) {
            return;
        }
        CompilationCacheEvalOrScript::Remove(&raw mut (*this).eval_global_.base, function_info);
        CompilationCacheEvalOrScript::Remove(&raw mut (*this).eval_contextual_.base, function_info);
        CompilationCacheEvalOrScript::Remove(&raw mut (*this).script_.base, function_info);
    }

    pub unsafe fn LookupScript(
        this: *mut Self,
        source: Handle_String_,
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
        source: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        js_function: DirectHandle_JSFunction,
        language_mode: LanguageMode,
        position: i32,
    ) {
        if IsNativeContext_Tagged_HeapObject(JSFunction::context(js_function.op_arrow().op_arrow().op_arrow()).base) {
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

    pub unsafe fn LookupEval(
        this: *mut Self,
        source: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        context: DirectHandle_Context,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let mut result = InfoCellPair::new();
        if !Self::IsEnabledScriptAndEval(this) {
            return result;
        }
        let mut cache_type = std::ptr::null::<i8>();
        let mut maybe_native_context = DirectHandle_NativeContext::new();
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
            let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
                Context::native_context(context.op_arrow().op_arrow().op_arrow()),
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

    pub unsafe fn LookupRegExp(
        this: *mut Self,
        original_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
    ) -> MaybeDirectHandle_RegExpData {
        CompilationCacheRegExp::Lookup(&raw mut (*this).reg_exp_, original_source, flags)
    }

    pub unsafe fn PutScript(
        this: *mut Self,
        source: Handle_String_,
        language_mode: LanguageMode,
        function_info: DirectHandle_SharedFunctionInfo,
    ) {
        if !Self::IsEnabledScript(this, language_mode) {
            return;
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::CompilationCacheEvent(
                Isolate::v8_file_logger(Self::isolate(this)),
                c"put".as_ptr(),
                c"script".as_ptr(),
                function_info.op_deref(),
            );
        }
        CompilationCacheScript::Put(&raw mut (*this).script_, source, function_info);
    }

    pub unsafe fn PutEval(
        this: *mut Self,
        source: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        js_function: DirectHandle_JSFunction,
        position: i32,
    ) {
        if !Self::IsEnabledScriptAndEval(this) {
            return;
        }
        let mut cache_type = std::ptr::null::<i8>();
        if IsNativeContext_Tagged_HeapObject(JSFunction::context(js_function.op_arrow().op_arrow().op_arrow()).base) {
            CompilationCacheEval::Put(&raw mut (*this).eval_global_, source, outer_info, js_function, position);
            cache_type = c"eval-global".as_ptr();
        } else {
            CompilationCacheEval::Put(&raw mut (*this).eval_contextual_, source, outer_info, js_function, position);
            cache_type = c"eval-contextual".as_ptr();
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::CompilationCacheEvent(
                Isolate::v8_file_logger(Self::isolate(this)),
                c"put".as_ptr(),
                cache_type,
                JSFunction::shared(js_function.op_arrow().op_arrow().op_arrow()),
            );
        }
    }

    pub unsafe fn PutRegExp(
        this: *mut Self,
        original_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        data: DirectHandle_RegExpData,
    ) {
        CompilationCacheRegExp::Put(&raw mut (*this).reg_exp_, original_source, flags, data);
    }

    pub unsafe fn Clear(this: *mut Self) {
        CompilationCacheEvalOrScript::Clear(&raw mut (*this).script_.base);
        CompilationCacheEvalOrScript::Clear(&raw mut (*this).eval_global_.base);
        CompilationCacheEvalOrScript::Clear(&raw mut (*this).eval_contextual_.base);
        CompilationCacheRegExp::Clear(&raw mut (*this).reg_exp_);
    }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        CompilationCacheEvalOrScript::Iterate(&raw mut (*this).script_.base, v);
        CompilationCacheEvalOrScript::Iterate(&raw mut (*this).eval_global_.base, v);
        CompilationCacheEvalOrScript::Iterate(&raw mut (*this).eval_contextual_.base, v);
        CompilationCacheRegExp::Iterate(&raw mut (*this).reg_exp_, v);
    }

    pub unsafe fn MarkCompactPrologue(this: *mut Self) {
        // Drop SFI entries with flushed bytecode.
        CompilationCacheScript::Age(&raw mut (*this).script_);
        CompilationCacheEval::Age(&raw mut (*this).eval_global_);
        CompilationCacheEval::Age(&raw mut (*this).eval_contextual_);
        // Drop entries in oldest generation.
        CompilationCacheRegExp::Age(&raw mut (*this).reg_exp_);
    }

    pub unsafe fn EnableScriptAndEval(this: *mut Self) { (*this).enabled_script_and_eval_ = true; }

    pub unsafe fn DisableScriptAndEval(this: *mut Self) {
        (*this).enabled_script_and_eval_ = false;
        Self::Clear(this);
    }
}

// The compilation cache consists of several sub-caches: one each for evals and
// scripts, which use this class as a base class, and a separate generational
// sub-cache for RegExps. Since the same source code string has different
// compiled code for scripts and evals, we use separate sub-caches for different
// compilation modes, to avoid retrieving the wrong result.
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

// Sub-cache for scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheScript {
    pub base: CompilationCacheEvalOrScript,
}

impl CompilationCacheScript {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { base: CompilationCacheEvalOrScript::new(isolate) } }
}

// Sub-cache for eval scripts. Two caches for eval are used. One for eval calls
// in native contexts and one for eval calls in other contexts. The cache
// considers the following pieces of information when checking for matching
// entries:
// 1. The source string.
// 2. The shared function info of the calling function.
// 3. Whether the source should be compiled as strict code or as sloppy code.
//    Note: Currently there are clients of CompileEval that always compile
//    sloppy code even if the calling function is a strict mode function.
//    More specifically these are the CompileString, DebugEvaluate and
//    DebugEvaluateGlobal runtime functions.
// 4. The start position of the calling scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheEval {
    pub base: CompilationCacheEvalOrScript,
}

impl CompilationCacheEval {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { base: CompilationCacheEvalOrScript::new(isolate) } }
}

// Sub-cache for regular expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheRegExp {
    pub isolate_: *mut Isolate,
    pub tables_: [Tagged_Object; 2],
}

impl CompilationCacheRegExp {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate_: isolate,
            tables_: {
                let mut v_1 = rt::room!([Tagged_Object; 2]);
                rt::construct_array(&raw mut v_1 as *mut Tagged_Object, 2usize, |e_2| *e_2 = Tagged_Object::new());
                v_1
            },
        }
    }

    // The number of generations for the RegExp sub cache.
    pub const kGenerations: i32 = 2;

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

// The compilation cache keeps shared function infos for compiled
// scripts and evals. The shared function infos are looked up using
// the source string as the key. For regular expressions the
// compilation data is cached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCache {
    pub isolate_: *mut Isolate,
    pub script_: CompilationCacheScript,
    pub eval_global_: CompilationCacheEval,
    pub eval_contextual_: CompilationCacheEval,
    pub reg_exp_: CompilationCacheRegExp,
    // Current enable state of the compilation cache for scripts and eval.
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
