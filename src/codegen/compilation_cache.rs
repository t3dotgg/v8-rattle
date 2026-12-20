// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compilation-cache.cc, src/codegen/compilation-cache.h

use std::ptr;
use crate::src::base::flags::Flags;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, LanguageMode, MinimumCapacity};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{cast, try_cast_direct_handle_2};
use crate::src::objects::compilation_cache_table::{
    CompilationCacheScriptLookupResult, CompilationCacheShape, CompilationCacheTable, InfoCellPair,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase, HashTableKey};
use crate::src::objects::heap_object::{is_native_context_heap_object, is_regexp_data_wrapper};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::{JSRegExpFlag, RegExpData, RegExpDataWrapper};
use crate::src::objects::objects::{CastTraitsNativeContext, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{FullObjectSlot, memset_pointer};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::NO_SOURCE_POSITION, src::objects::heap_object::is_fixed_array,
    src::objects::heap_object::is_weak_fixed_array,
};

/// The compilation cache consists of several sub-caches: one each for evals and
/// scripts, which use this class as a base class, and a separate generational
/// sub-cache for RegExps. Since the same source code string has different
/// compiled code for scripts and evals, we use separate sub-caches for different
/// compilation modes, to avoid retrieving the wrong result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheEvalOrScript {
    pub isolate: *mut Isolate,
    pub table: TaggedObject,
}

impl CompilationCacheEvalOrScript {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate, table: TaggedObject::new() } }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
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
    pub isolate: *mut Isolate,
    /// One for each generation.
    pub tables: [TaggedObject; CompilationCacheRegExp::GENERATIONS as usize],
}

impl CompilationCacheRegExp {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate,
            tables: {
                let mut v = rt::room!([TaggedObject; 2]);
                rt::construct_array(&raw mut v as *mut TaggedObject, rt::len(&raw const v), |e_2| {
                    *e_2 = TaggedObject::new()
                });
                v
            },
        }
    }

    /// The number of generations for the RegExp sub cache.
    pub const GENERATIONS: i32 = 2;

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

/// The compilation cache keeps shared function infos for compiled
/// scripts and evals. The shared function infos are looked up using
/// the source string as the key. For regular expressions the
/// compilation data is cached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCache {
    pub isolate: *mut Isolate,
    pub script: CompilationCacheScript,
    pub eval_global: CompilationCacheEval,
    pub eval_contextual: CompilationCacheEval,
    pub reg_exp: CompilationCacheRegExp,
    /// Current enable state of the compilation cache for scripts and eval.
    pub enabled_script_and_eval: bool,
}

impl CompilationCache {
    #[inline]
    pub unsafe fn is_enabled_script_and_eval(this: *const Self) -> bool {
        V8_FLAGS.compilation_cache.to_value() && (*this).enabled_script_and_eval
    }

    #[inline]
    pub unsafe fn is_enabled_script(this: *mut Self, language_mode: LanguageMode) -> bool {
        // Tests can change v8_flags.use_strict at runtime. The compilation cache
        // only contains scripts which were compiled with the default language mode.
        Self::is_enabled_script_and_eval(this) && matches!(language_mode, LanguageMode::Sloppy)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

/// Initial size of each compilation cache table allocated.
pub const INITIAL_CACHE_SIZE: i32 = 64;

impl CompilationCache {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).script = CompilationCacheScript::new(isolate);
        (*this).eval_global = CompilationCacheEval::new(isolate);
        (*this).eval_contextual = CompilationCacheEval::new(isolate);
        (*this).reg_exp = CompilationCacheRegExp::new(isolate);
        (*this).enabled_script_and_eval = true;
    }
}

impl CompilationCacheEvalOrScript {
    /// Allocates the table if it didn't yet exist.
    pub unsafe fn get_table(this: *mut Self) -> Handle<CompilationCacheTable> {
        if is_undefined_object((*this).table) {
            return HashTable::<CompilationCacheTable, CompilationCacheShape>::make(
                Self::isolate(this),
                INITIAL_CACHE_SIZE as u32,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        handle::<CompilationCacheTable, Tagged<CompilationCacheTable>>(
            cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>((*this).table),
            Self::isolate(this),
        )
    }
}

impl CompilationCacheRegExp {
    /// Gets the compilation cache tables for a specific generation. Allocates the
    /// table if it does not yet exist.
    pub unsafe fn get_table(this: *mut Self, generation: i32) -> DirectHandle<CompilationCacheTable> {
        rt::dcheck!(generation < Self::GENERATIONS);
        let result: DirectHandle<CompilationCacheTable>;
        if is_undefined_object(*(&raw mut (*this).tables as *mut TaggedObject).offset(generation as isize)) {
            result = DirectHandle::from_handle(HashTable::<CompilationCacheTable, CompilationCacheShape>::make(
                Self::isolate(this),
                INITIAL_CACHE_SIZE as u32,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            TaggedObject::assign(
                (&raw mut (*this).tables as *mut TaggedObject).offset(generation as isize),
                result.deref().base.base,
            );
        } else {
            let table = cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>(
                *(&raw mut (*this).tables as *mut TaggedObject).offset(generation as isize),
            );
            result = DirectHandle::with_object(table, Self::isolate(this));
        }
        result
    }

    /// Ages the sub-cache by evicting the oldest generation and creating a new
    /// young generation.
    pub unsafe fn age(this: *mut Self) {
        const { assert!(Self::GENERATIONS > 1) };
        // Age the generations implicitly killing off the oldest.
        let mut i = Self::GENERATIONS - 1;
        while i > 0 {
            *(&raw mut (*this).tables as *mut TaggedObject).offset(i as isize) =
                *(&raw mut (*this).tables as *mut TaggedObject).offset((i - 1) as isize);
            i -= 1;
        }
        // Set the first generation as unborn.
        TaggedObject::assign(
            &raw mut (*this).tables[0],
            ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
        );
    }
}

impl CompilationCacheScript {
    pub unsafe fn age(this: *mut Self) {
        if is_undefined_object((*this).base.table) {
            return;
        }
        let table = cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>((*this).base.table);
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let mut key = TaggedObject::new();
                if !HashTable::to_key::<
                    { HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE },
                    { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX },
                    BaseShape<*mut HashTableKey>,
                >(
                    table.arrow() as *mut HashTable<CompilationCacheTable, CompilationCacheShape>, entry, &raw mut key
                ) {
                    break 'next;
                }
                rt::dcheck!(is_weak_fixed_array(key));
                let value = CompilationCacheTable::primary_value_at(table.arrow(), entry);
                if !is_undefined_object(value) {
                    let info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(value);
                    // Clear entries after Bytecode was flushed from SFI.
                    if !SharedFunctionInfo::has_bytecode_array(info.arrow()) {
                        CompilationCacheTable::set_primary_value_at(
                            table.arrow(),
                            entry,
                            TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(CompilationCacheEvalOrScript::isolate(
                                    this as *const CompilationCacheEvalOrScript,
                                ))
                                .undefined_value()
                                .base
                                .base
                                .base,
                            ),
                            WriteBarrierMode::SKIP_WRITE_BARRIER,
                        );
                    }
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
    }
}

impl CompilationCacheEval {
    pub unsafe fn age(this: *mut Self) {
        if is_undefined_object((*this).base.table) {
            return;
        }
        let table = cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>((*this).base.table);
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let mut key = TaggedObject::new();
                if !HashTable::to_key::<
                    { HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE },
                    { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX },
                    BaseShape<*mut HashTableKey>,
                >(
                    table.arrow() as *mut HashTable<CompilationCacheTable, CompilationCacheShape>, entry, &raw mut key
                ) {
                    break 'next;
                }
                rt::dcheck!(is_fixed_array(key));
                // The ageing mechanism for eval caches.
                let info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    CompilationCacheTable::primary_value_at(table.arrow(), entry),
                );
                // Clear entries after Bytecode was flushed from SFI.
                if !SharedFunctionInfo::has_bytecode_array(info.arrow()) {
                    CompilationCacheTable::remove_entry(table.arrow(), entry);
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
    }
}

impl CompilationCacheEvalOrScript {
    /// GC support.
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        RootVisitor::dyn_visit_root_pointer(
            v,
            Root::CompilationCache,
            ptr::null(),
            FullObjectSlot::with_object(
                &raw mut (*this).table as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
    }
}

impl CompilationCacheRegExp {
    /// GC support.
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        RootVisitor::visit_root_pointers(
            v,
            Root::CompilationCache,
            ptr::null(),
            FullObjectSlot::with_object(
                &raw mut (*this).tables[0] as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
            FullObjectSlot::with_object(
                (&raw mut (*this).tables as *mut TaggedObject).offset(Self::GENERATIONS as isize)
                    as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
    }
}

impl CompilationCacheEvalOrScript {
    /// Clears this sub-cache evicting all its content.
    pub unsafe fn clear(this: *mut Self) {
        TaggedObject::assign(
            &raw mut (*this).table,
            ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
        );
    }
}

impl CompilationCacheRegExp {
    /// Clears this sub-cache evicting all its content.
    pub unsafe fn clear(this: *mut Self) {
        memset_pointer(
            FullObjectSlot::with_object(
                &raw mut (*this).tables as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
            ),
            Self::GENERATIONS as usize,
        );
    }
}

impl CompilationCacheEvalOrScript {
    /// Removes given shared function info from sub-cache.
    pub unsafe fn remove(this: *mut Self, function_info: DirectHandle<SharedFunctionInfo>) {
        if is_undefined_object((*this).table) {
            return;
        }
        CompilationCacheTable::remove(
            cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>((*this).table).arrow(),
            TaggedObject::from_tagged_impl(function_info.deref().base.base),
        );
    }
}

impl CompilationCacheScript {
    pub unsafe fn lookup(
        this: *mut Self,
        source: Handle<String>,
        script_details: *const ScriptDetails,
    ) -> CompilationCacheScriptLookupResult {
        let table = DirectHandle::from_handle(CompilationCacheEvalOrScript::get_table(
            this as *mut CompilationCacheEvalOrScript,
        ));
        let result = CompilationCacheTable::lookup_script(
            table,
            source,
            script_details,
            CompilationCacheEvalOrScript::isolate(this as *const CompilationCacheEvalOrScript),
        );
        let mut script = DirectHandle::<Script>::new();
        if CompilationCacheScriptLookupResult::script(&raw const result).to_handle_direct_handle(&raw mut script) {
            let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
            if CompilationCacheScriptLookupResult::toplevel_sfi(&raw const result).to_handle_direct_handle(&raw mut sfi)
            {
                StatsCounter::increment(
                    Counters::compilation_cache_hits(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                        this as *const CompilationCacheEvalOrScript,
                    ))),
                    1,
                );
                if V8_FLAGS.log.to_value() {
                    V8FileLogger::compilation_cache_event(
                        Isolate::v8_file_logger(CompilationCacheEvalOrScript::isolate(
                            this as *const CompilationCacheEvalOrScript,
                        )),
                        c"hit".as_ptr(),
                        c"script".as_ptr(),
                        sfi.deref(),
                    );
                }
            } else {
                StatsCounter::increment(
                    Counters::compilation_cache_partial_hits(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                        this as *const CompilationCacheEvalOrScript,
                    ))),
                    1,
                );
            }
        } else {
            StatsCounter::increment(
                Counters::compilation_cache_misses(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                    this as *const CompilationCacheEvalOrScript,
                ))),
                1,
            );
        }
        result
    }

    pub unsafe fn put(this: *mut Self, source: Handle<String>, function_info: DirectHandle<SharedFunctionInfo>) {
        let table = CompilationCacheEvalOrScript::get_table(this as *mut CompilationCacheEvalOrScript);
        TaggedObject::assign(
            &raw mut (*this).base.table,
            CompilationCacheTable::put_script(
                table,
                source,
                MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                function_info,
                CompilationCacheEvalOrScript::isolate(this as *const CompilationCacheEvalOrScript),
            )
            .deref()
            .base
            .base,
        );
    }
}

impl CompilationCacheEval {
    pub unsafe fn update_eval(
        this: *mut Self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let table = DirectHandle::from_handle(CompilationCacheEvalOrScript::get_table(
            this as *mut CompilationCacheEvalOrScript,
        ));
        CompilationCacheTable::update_eval(table, source, outer_info, js_function, language_mode, position);
    }

    pub unsafe fn lookup(
        this: *mut Self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        native_context: DirectHandle<NativeContext>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let table = DirectHandle::from_handle(CompilationCacheEvalOrScript::get_table(
            this as *mut CompilationCacheEvalOrScript,
        ));
        let result =
            CompilationCacheTable::lookup_eval(table, source, outer_info, native_context, language_mode, position);
        if InfoCellPair::has_shared(&raw const result) {
            StatsCounter::increment(
                Counters::compilation_cache_hits(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                    this as *const CompilationCacheEvalOrScript,
                ))),
                1,
            );
        } else {
            StatsCounter::increment(
                Counters::compilation_cache_misses(Isolate::counters(CompilationCacheEvalOrScript::isolate(
                    this as *const CompilationCacheEvalOrScript,
                ))),
                1,
            );
        }
        result
    }

    pub unsafe fn put(
        this: *mut Self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) {
        let table = DirectHandle::from_handle(CompilationCacheEvalOrScript::get_table(
            this as *mut CompilationCacheEvalOrScript,
        ));
        TaggedObject::assign(
            &raw mut (*this).base.table,
            CompilationCacheTable::put_eval(table, source, outer_info, js_function, position).deref().base.base,
        );
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn lookup(
        this: *mut Self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
    ) -> MaybeDirectHandle<RegExpData> {
        rt::scoped!(HandleScope, scope = HandleScope::new(Self::isolate(this)));
        // Make sure not to leak the table into the surrounding handle
        // scope. Otherwise, we risk keeping old tables around even after
        // having cleared the cache.
        let mut result = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
        ));
        let mut generation: i32 = 0;
        while generation < Self::GENERATIONS {
            let table = Self::get_table(this, generation);
            result = CompilationCacheTable::lookup_regexp(table.arrow().arrow().arrow(), original_source, flags);
            if is_regexp_data_wrapper(result.deref_object()) {
                break;
            }
            generation += 1;
        }
        if is_regexp_data_wrapper(result.deref_object()) {
            let data = Handle::with_object(
                RegExpDataWrapper::data(
                    cast::<RegExpDataWrapper, Object, _, DirectHandle<RegExpDataWrapper>>(result)
                        .arrow()
                        .arrow()
                        .arrow(),
                    IsolateForSandbox::new(Self::isolate(this)),
                ),
                Self::isolate(this),
            );
            if generation != 0 {
                Self::put(this, original_source, flags, DirectHandle::from_handle(data));
            }
            StatsCounter::increment(Counters::compilation_cache_hits(Isolate::counters(Self::isolate(this))), 1);
            MaybeDirectHandle::<RegExpData>::from_handle(HandleScope::close_and_escape::<_, Tagged<RegExpData>>(
                &raw mut scope,
                data,
            ))
        } else {
            StatsCounter::increment(Counters::compilation_cache_misses(Isolate::counters(Self::isolate(this))), 1);
            MaybeDirectHandle::<RegExpData>::new()
        }
    }

    pub unsafe fn put(
        this: *mut Self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        data: DirectHandle<RegExpData>,
    ) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let table = Self::get_table(this, 0);
        TaggedObject::assign(
            &raw mut (*this).tables[0],
            CompilationCacheTable::put_regexp(Self::isolate(this), table, original_source, flags, data)
                .deref()
                .base
                .base,
        );
    }
}

impl CompilationCache {
    /// Remove given shared function info from all caches.
    pub unsafe fn remove(this: *mut Self, function_info: DirectHandle<SharedFunctionInfo>) {
        if !Self::is_enabled_script_and_eval(this) {
            return;
        }
        CompilationCacheEvalOrScript::remove(&raw mut (*this).eval_global.base, function_info);
        CompilationCacheEvalOrScript::remove(&raw mut (*this).eval_contextual.base, function_info);
        CompilationCacheEvalOrScript::remove(&raw mut (*this).script.base, function_info);
    }

    /// Finds the Script and root SharedFunctionInfo for a script source string.
    /// Returns empty handles if the cache doesn't contain a script for the given
    /// source string with the right origin.
    pub unsafe fn lookup_script(
        this: *mut Self,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        language_mode: LanguageMode,
    ) -> CompilationCacheScriptLookupResult {
        if !Self::is_enabled_script(this, language_mode) {
            return CompilationCacheScriptLookupResult::new();
        }
        CompilationCacheScript::lookup(&raw mut (*this).script, source, script_details)
    }

    pub unsafe fn update_eval(
        this: *mut Self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        if is_native_context_heap_object(JSFunction::context(js_function.arrow().arrow().arrow()).base) {
            CompilationCacheEval::update_eval(
                &raw mut (*this).eval_global,
                source,
                outer_info,
                js_function,
                language_mode,
                position,
            );
        } else {
            rt::dcheck!(position != NO_SOURCE_POSITION);
            CompilationCacheEval::update_eval(
                &raw mut (*this).eval_contextual,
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
    pub unsafe fn lookup_eval(
        this: *mut Self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let mut result = InfoCellPair::new();
        if !Self::is_enabled_script_and_eval(this) {
            return result;
        }
        let mut maybe_native_context = DirectHandle::<NativeContext>::new();
        let cache_type: *const i8;
        if try_cast_direct_handle_2::<_, _, CastTraitsNativeContext>(context, &raw mut maybe_native_context) {
            result = CompilationCacheEval::lookup(
                &raw mut (*this).eval_global,
                source,
                outer_info,
                maybe_native_context,
                language_mode,
                position,
            );
            cache_type = c"eval-global".as_ptr();
        } else {
            rt::dcheck!(position != NO_SOURCE_POSITION);
            let native_context = DirectHandle::with_object(
                Context::native_context(context.arrow().arrow().arrow()),
                Self::isolate(this),
            );
            result = CompilationCacheEval::lookup(
                &raw mut (*this).eval_contextual,
                source,
                outer_info,
                native_context,
                language_mode,
                position,
            );
            cache_type = c"eval-contextual".as_ptr();
        }
        if InfoCellPair::has_shared(&raw const result) {
            if V8_FLAGS.log.to_value() {
                V8FileLogger::compilation_cache_event(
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
    pub unsafe fn lookup_regexp(
        this: *mut Self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
    ) -> MaybeDirectHandle<RegExpData> {
        CompilationCacheRegExp::lookup(&raw mut (*this).reg_exp, original_source, flags)
    }

    /// Associate the (source, kind) pair to the shared function
    /// info. This may overwrite an existing mapping.
    pub unsafe fn put_script(
        this: *mut Self,
        source: Handle<String>,
        language_mode: LanguageMode,
        function_info: DirectHandle<SharedFunctionInfo>,
    ) {
        if !Self::is_enabled_script(this, language_mode) {
            return;
        }
        if V8_FLAGS.log.to_value() {
            V8FileLogger::compilation_cache_event(
                Isolate::v8_file_logger(Self::isolate(this)),
                c"put".as_ptr(),
                c"script".as_ptr(),
                function_info.deref(),
            );
        }
        CompilationCacheScript::put(&raw mut (*this).script, source, function_info);
    }

    /// Associate the (source, context->closure()->shared(), kind) triple
    /// with the shared function info. This may overwrite an existing mapping.
    pub unsafe fn put_eval(
        this: *mut Self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) {
        if !Self::is_enabled_script_and_eval(this) {
            return;
        }
        let cache_type: *const i8 =
            if is_native_context_heap_object(JSFunction::context(js_function.arrow().arrow().arrow()).base) {
                CompilationCacheEval::put(&raw mut (*this).eval_global, source, outer_info, js_function, position);
                c"eval-global".as_ptr()
            } else {
                rt::dcheck!(position != NO_SOURCE_POSITION);
                CompilationCacheEval::put(&raw mut (*this).eval_contextual, source, outer_info, js_function, position);
                c"eval-contextual".as_ptr()
            };
        if V8_FLAGS.log.to_value() {
            V8FileLogger::compilation_cache_event(
                Isolate::v8_file_logger(Self::isolate(this)),
                c"put".as_ptr(),
                cache_type,
                JSFunction::shared(js_function.arrow().arrow().arrow()),
            );
        }
    }

    /// Associate the (source, flags) pair to the given regexp data.
    /// This may overwrite an existing mapping.
    pub unsafe fn put_regexp(
        this: *mut Self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        data: DirectHandle<RegExpData>,
    ) {
        CompilationCacheRegExp::put(&raw mut (*this).reg_exp, original_source, flags, data);
    }

    /// Clear the cache - also used to initialize the cache at startup.
    pub unsafe fn clear(this: *mut Self) {
        CompilationCacheEvalOrScript::clear(&raw mut (*this).script.base);
        CompilationCacheEvalOrScript::clear(&raw mut (*this).eval_global.base);
        CompilationCacheEvalOrScript::clear(&raw mut (*this).eval_contextual.base);
        CompilationCacheRegExp::clear(&raw mut (*this).reg_exp);
    }

    /// GC support.
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        CompilationCacheEvalOrScript::iterate(&raw mut (*this).script.base, v);
        CompilationCacheEvalOrScript::iterate(&raw mut (*this).eval_global.base, v);
        CompilationCacheEvalOrScript::iterate(&raw mut (*this).eval_contextual.base, v);
        CompilationCacheRegExp::iterate(&raw mut (*this).reg_exp, v);
    }

    /// Notify the cache that a mark-sweep garbage collection is about to
    /// take place. This is used to retire entries from the cache to
    /// avoid keeping them alive too long without using them.
    pub unsafe fn mark_compact_prologue(this: *mut Self) {
        // Drop SFI entries with flushed bytecode.
        CompilationCacheScript::age(&raw mut (*this).script);
        CompilationCacheEval::age(&raw mut (*this).eval_global);
        CompilationCacheEval::age(&raw mut (*this).eval_contextual);
        // Drop entries in oldest generation.
        CompilationCacheRegExp::age(&raw mut (*this).reg_exp);
    }

    /// Enable/disable compilation cache. Used by debugger to disable compilation
    /// cache during debugging so that eval and new scripts are always compiled.
    /// TODO(bmeurer, chromium:992277): The RegExp cache cannot be enabled and/or
    /// disabled, since it doesn't affect debugging. However ideally the other
    /// caches should also be always on, even in the presence of the debugger,
    /// but at this point there are too many unclear invariants, and so I decided
    /// to just fix the pressing performance problem for RegExp individually first.
    pub unsafe fn enable_script_and_eval(this: *mut Self) { (*this).enabled_script_and_eval = true; }

    pub unsafe fn disable_script_and_eval(this: *mut Self) {
        (*this).enabled_script_and_eval = false;
        Self::clear(this);
    }
}
