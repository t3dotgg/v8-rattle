// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compilation-cache.cc, src/codegen/compilation-cache.h

use crate::src::base::flags::Flags;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{AllocationType, LanguageMode, MinimumCapacity};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::casting::{cast, try_cast_direct_handle_2};
use crate::src::objects::compilation_cache_table::{
    CompilationCacheScriptLookupResult, CompilationCacheShape, CompilationCacheTable, InfoCellPair,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableKey};
use crate::src::objects::heap_object::{is_native_context_heap_object, is_regexp_data_wrapper};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::{JSRegExpFlag, RegExpData, RegExpDataWrapper};
use crate::src::objects::objects::{CastTraitsNativeContext, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{FullObjectSlot, memset_pointer};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::NO_SOURCE_POSITION, src::objects::heap_object::is_weak_fixed_array};

/// The compilation cache consists of several sub-caches: one each for evals and
/// scripts, which use this class as a base class, and a separate generational
/// sub-cache for RegExps. Since the same source code string has different
/// compiled code for scripts and evals, we use separate sub-caches for different
/// compilation modes, to avoid retrieving the wrong result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheEvalOrScript {
    pub isolate: Ptr<Isolate>,
    pub table: TaggedObject,
}

impl CompilationCacheEvalOrScript {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, table: TaggedObject::new() } }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

/// Sub-cache for scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheScript {
    pub base: CompilationCacheEvalOrScript,
}

rt::derives!(CompilationCacheScript, base: CompilationCacheEvalOrScript);

impl CompilationCacheScript {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { base: CompilationCacheEvalOrScript::new(isolate) } }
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

rt::derives!(CompilationCacheEval, base: CompilationCacheEvalOrScript);

impl CompilationCacheEval {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { base: CompilationCacheEvalOrScript::new(isolate) } }
}

/// Sub-cache for regular expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheRegExp {
    pub isolate: Ptr<Isolate>,
    /// One for each generation.
    pub tables: [TaggedObject; CompilationCacheRegExp::GENERATIONS as usize],
}

impl CompilationCacheRegExp {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        Self {
            isolate,
            tables: {
                let mut v = rt::room!([TaggedObject; 2]);
                rt::construct_array(v.p().cast::<TaggedObject>(), rt::len(v.p()), |e_2| *e_2.m() = TaggedObject::new());
                v
            },
        }
    }

    /// The number of generations for the RegExp sub cache.
    pub const GENERATIONS: i32 = 2;

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

/// The compilation cache keeps shared function infos for compiled
/// scripts and evals. The shared function infos are looked up using
/// the source string as the key. For regular expressions the
/// compilation data is cached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCache {
    pub isolate: Ptr<Isolate>,
    pub script: CompilationCacheScript,
    pub eval_global: CompilationCacheEval,
    pub eval_contextual: CompilationCacheEval,
    pub reg_exp: CompilationCacheRegExp,
    /// Current enable state of the compilation cache for scripts and eval.
    pub enabled_script_and_eval: bool,
}

impl CompilationCache {
    #[inline]
    pub unsafe fn is_enabled_script_and_eval(&self) -> bool {
        V8_FLAGS.compilation_cache.to_value() && self.enabled_script_and_eval
    }

    #[inline]
    pub unsafe fn is_enabled_script(&self, language_mode: LanguageMode) -> bool {
        // Tests can change v8_flags.use_strict at runtime. The compilation cache
        // only contains scripts which were compiled with the default language mode.
        self.is_enabled_script_and_eval() && matches!(language_mode, LanguageMode::Sloppy)
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

/// Initial size of each compilation cache table allocated.
pub const INITIAL_CACHE_SIZE: i32 = 64;

impl CompilationCache {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().script = CompilationCacheScript::new(isolate);
        self.m().eval_global = CompilationCacheEval::new(isolate);
        self.m().eval_contextual = CompilationCacheEval::new(isolate);
        self.m().reg_exp = CompilationCacheRegExp::new(isolate);
        self.m().enabled_script_and_eval = true;
    }
}

impl CompilationCacheEvalOrScript {
    /// Allocates the table if it didn't yet exist.
    pub unsafe fn get_table(&self) -> Handle_2<CompilationCacheTable> {
        if is_undefined_object(self.table) {
            return HashTable::<CompilationCacheTable, CompilationCacheShape>::make(
                self.isolate(),
                INITIAL_CACHE_SIZE as u32,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        handle(cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>(self.table), self.isolate())
    }
}

impl CompilationCacheRegExp {
    /// Gets the compilation cache tables for a specific generation. Allocates the
    /// table if it does not yet exist.
    pub unsafe fn get_table(&self, generation: i32) -> DirectHandle<CompilationCacheTable> {
        rt::dcheck!(generation < Self::GENERATIONS);
        let result: DirectHandle<CompilationCacheTable>;
        if is_undefined_object(*self.tables.p().cast::<TaggedObject>().offset(generation as isize)) {
            result = <DirectHandle<CompilationCacheTable>>::from_handle(HashTable::<
                CompilationCacheTable,
                CompilationCacheShape,
            >::make(
                self.isolate(),
                INITIAL_CACHE_SIZE as u32,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            self.tables.p().cast::<TaggedObject>().offset(generation as isize).assign(result.deref().base.base);
        } else {
            let table = cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>(
                *self.tables.p().cast::<TaggedObject>().offset(generation as isize),
            );
            result = <DirectHandle<CompilationCacheTable>>::with_object(table, self.isolate());
        }
        result
    }

    /// Ages the sub-cache by evicting the oldest generation and creating a new
    /// young generation.
    pub unsafe fn age(&self) {
        const { assert!(Self::GENERATIONS > 1) };
        // Age the generations implicitly killing off the oldest.
        let mut i = Self::GENERATIONS - 1;
        while i > 0 {
            *self.tables.p().cast::<TaggedObject>().offset(i as isize).m() =
                *self.tables.p().cast::<TaggedObject>().offset((i - 1) as isize);
            i -= 1;
        }
        // Set the first generation as unborn.
        self.tables[0].assign(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base);
    }
}

impl CompilationCacheScript {
    pub unsafe fn age(&self) {
        if is_undefined_object(self.table) {
            return;
        }
        let table = cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>(self.table);
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let entry = begin.deref();
                let mut key = TaggedObject::new();
                if !table.to_key::<{ HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX }, BaseShape<Ptr<HashTableKey>>>(entry, key.p()) {
                    break 'next;
                }
                rt::dcheck!(is_weak_fixed_array(key));
                let value = table.primary_value_at(entry);
                if !is_undefined_object(value) {
                    let info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(value);
                    // Clear entries after Bytecode was flushed from SFI.
                    if !info.has_bytecode_array() {
                        table.set_primary_value_at(
                            entry,
                            TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
                            ),
                            WriteBarrierMode::SKIP_WRITE_BARRIER,
                        );
                    }
                }
            }
            begin.inc();
        }
    }
}

impl CompilationCacheEval {
    pub unsafe fn age(&self) {
        if is_undefined_object(self.table) {
            return;
        }
        let table = cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>(self.table);
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let entry = begin.deref();
                let mut key = TaggedObject::new();
                if !table.to_key::<{ HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX }, BaseShape<Ptr<HashTableKey>>>(entry, key.p()) {
                    break 'next;
                }
                table.age_eval_entry(entry);
            }
            begin.inc();
        }
    }
}

impl CompilationCacheEvalOrScript {
    /// GC support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        v.dyn_visit_root_pointer(
            Root::CompilationCache,
            Ptr::null(),
            FullObjectSlot::with_object(self.table.p().cast()),
        );
    }
}

impl CompilationCacheRegExp {
    /// GC support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        v.visit_root_pointers(
            Root::CompilationCache,
            Ptr::null(),
            FullObjectSlot::with_object(self.tables[0].p().cast()),
            FullObjectSlot::with_object(
                self.tables.p().cast::<TaggedObject>().offset(Self::GENERATIONS as isize).cast(),
            ),
        );
    }
}

impl CompilationCacheEvalOrScript {
    /// Clears this sub-cache evicting all its content.
    pub unsafe fn clear(&self) {
        self.table.assign(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base);
    }
}

impl CompilationCacheRegExp {
    /// Clears this sub-cache evicting all its content.
    pub unsafe fn clear(&self) {
        memset_pointer(
            FullObjectSlot::with_object(self.tables.p().cast()),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
            ),
            Self::GENERATIONS as usize,
        );
    }
}

impl CompilationCacheEvalOrScript {
    /// Removes given shared function info from sub-cache.
    pub unsafe fn remove(&self, function_info: DirectHandle<SharedFunctionInfo>) {
        if is_undefined_object(self.table) {
            return;
        }
        cast::<CompilationCacheTable, Object, _, Tagged<CompilationCacheTable>>(self.table)
            .remove(TaggedObject::from_tagged_impl(function_info.deref().base.base));
    }
}

impl CompilationCacheScript {
    pub unsafe fn lookup(
        &self,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
    ) -> CompilationCacheScriptLookupResult {
        let table = <DirectHandle<CompilationCacheTable>>::from_handle(self.get_table());
        let result = CompilationCacheTable::lookup_script(table, source, script_details, self.isolate());
        let mut script = <DirectHandle<Script>>::new();
        if result.script().to_handle_direct_handle(script.p()) {
            let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
            if result.toplevel_sfi().to_handle_direct_handle(sfi.p()) {
                self.isolate().counters().compilation_cache_hits().increment(1);
                if V8_FLAGS.log.to_value() {
                    self.isolate().v8_file_logger().compilation_cache_event(c"hit".p(), c"script".p(), sfi.deref());
                }
            } else {
                self.isolate().counters().compilation_cache_partial_hits().increment(1);
            }
        } else {
            self.isolate().counters().compilation_cache_misses().increment(1);
        }
        result
    }

    pub unsafe fn put(&self, source: Handle_2<String>, function_info: DirectHandle<SharedFunctionInfo>) {
        let table = self.get_table();
        self.table.assign(
            CompilationCacheTable::put_script(
                table,
                source,
                MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                function_info,
                self.isolate(),
            )
            .deref()
            .base
            .base,
        );
    }
}

impl CompilationCacheEval {
    pub unsafe fn update_eval(
        &self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let table = <DirectHandle<CompilationCacheTable>>::from_handle(self.get_table());
        CompilationCacheTable::update_eval(table, source, outer_info, js_function, language_mode, position);
    }

    pub unsafe fn lookup(
        &self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        native_context: DirectHandle<NativeContext>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let table = <DirectHandle<CompilationCacheTable>>::from_handle(self.get_table());
        let result =
            CompilationCacheTable::lookup_eval(table, source, outer_info, native_context, language_mode, position);
        if result.has_shared() {
            self.isolate().counters().compilation_cache_hits().increment(1);
        } else {
            self.isolate().counters().compilation_cache_misses().increment(1);
        }
        result
    }

    pub unsafe fn put(
        &self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) {
        let table = <DirectHandle<CompilationCacheTable>>::from_handle(self.get_table());
        self.table.assign(
            CompilationCacheTable::put_eval(table, source, outer_info, js_function, position).deref().base.base,
        );
    }
}

impl CompilationCacheRegExp {
    pub unsafe fn lookup(
        &self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
    ) -> MaybeDirectHandle<RegExpData> {
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate()));
        // Make sure not to leak the table into the surrounding handle
        // scope. Otherwise, we risk keeping old tables around even after
        // having cleared the cache.
        let mut result =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.isolate().factory().undefined_value());
        let mut generation: i32 = 0;
        while generation < Self::GENERATIONS {
            let table = self.get_table(generation);
            result = table.lookup_regexp(original_source, flags);
            if is_regexp_data_wrapper(result.deref_object()) {
                break;
            }
            generation += 1;
        }
        if is_regexp_data_wrapper(result.deref_object()) {
            let data = Handle_2::with_object(
                cast::<RegExpDataWrapper, Object, _, DirectHandle<RegExpDataWrapper>>(result)
                    .data(IsolateForSandbox::from_isolate(self.isolate())),
                self.isolate(),
            );
            if generation != 0 {
                self.put(original_source, flags, DirectHandle::from_handle(data));
            }
            self.isolate().counters().compilation_cache_hits().increment(1);
            MaybeDirectHandle::<RegExpData>::from_handle::<RegExpData, _>(scope.close_and_escape(data))
        } else {
            self.isolate().counters().compilation_cache_misses().increment(1);
            MaybeDirectHandle::<RegExpData>::new()
        }
    }

    pub unsafe fn put(
        &self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        data: DirectHandle<RegExpData>,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let table = self.get_table(0);
        self.tables[0].assign(
            CompilationCacheTable::put_regexp(self.isolate(), table, original_source, flags, data).deref().base.base,
        );
    }
}

impl CompilationCache {
    /// Remove given shared function info from all caches.
    pub unsafe fn remove(&self, function_info: DirectHandle<SharedFunctionInfo>) {
        if !self.is_enabled_script_and_eval() {
            return;
        }
        self.eval_global.remove(function_info);
        self.eval_contextual.remove(function_info);
        self.script.remove(function_info);
    }

    /// Finds the Script and root SharedFunctionInfo for a script source string.
    /// Returns empty handles if the cache doesn't contain a script for the given
    /// source string with the right origin.
    pub unsafe fn lookup_script(
        &self,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        language_mode: LanguageMode,
    ) -> CompilationCacheScriptLookupResult {
        if !self.is_enabled_script(language_mode) {
            return CompilationCacheScriptLookupResult::new();
        }
        self.script.lookup(source, script_details)
    }

    pub unsafe fn update_eval(
        &self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        if is_native_context_heap_object(js_function.context().base) {
            self.eval_global.update_eval(source, outer_info, js_function, language_mode, position);
        } else {
            rt::dcheck!(position != NO_SOURCE_POSITION);
            self.eval_contextual.update_eval(source, outer_info, js_function, language_mode, position);
        }
    }

    /// Finds the shared function info for a source string for eval in a
    /// given context.  Returns an empty handle if the cache doesn't
    /// contain a script for the given source string.
    pub unsafe fn lookup_eval(
        &self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let mut result = InfoCellPair::new();
        if !self.is_enabled_script_and_eval() {
            return result;
        }
        let mut maybe_native_context = <DirectHandle<NativeContext>>::new();
        let cache_type: Ptr<i8>;
        if try_cast_direct_handle_2::<_, _, CastTraitsNativeContext>(context, maybe_native_context.p()) {
            result = self.eval_global.lookup(source, outer_info, maybe_native_context, language_mode, position);
            cache_type = c"eval-global".p();
        } else {
            rt::dcheck!(position != NO_SOURCE_POSITION);
            let native_context = <DirectHandle<NativeContext>>::with_object(context.native_context(), self.isolate());
            result = self.eval_contextual.lookup(source, outer_info, native_context, language_mode, position);
            cache_type = c"eval-contextual".p();
        }
        if result.has_shared() {
            if V8_FLAGS.log.to_value() {
                self.isolate().v8_file_logger().compilation_cache_event(c"hit".p(), cache_type, result.shared());
            }
        }
        result
    }

    /// Returns the regexp data associated with the given regexp if it
    /// is in cache, otherwise an empty handle.
    pub unsafe fn lookup_regexp(
        &self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
    ) -> MaybeDirectHandle<RegExpData> {
        self.reg_exp.lookup(original_source, flags)
    }

    /// Associate the (source, kind) pair to the shared function
    /// info. This may overwrite an existing mapping.
    pub unsafe fn put_script(
        &self,
        source: Handle_2<String>,
        language_mode: LanguageMode,
        function_info: DirectHandle<SharedFunctionInfo>,
    ) {
        if !self.is_enabled_script(language_mode) {
            return;
        }
        if V8_FLAGS.log.to_value() {
            self.isolate().v8_file_logger().compilation_cache_event(c"put".p(), c"script".p(), function_info.deref());
        }
        self.script.put(source, function_info);
    }

    /// Associate the (source, context->closure()->shared(), kind) triple
    /// with the shared function info. This may overwrite an existing mapping.
    pub unsafe fn put_eval(
        &self,
        source: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) {
        if !self.is_enabled_script_and_eval() {
            return;
        }
        let cache_type: Ptr<i8> = if is_native_context_heap_object(js_function.context().base) {
            self.eval_global.put(source, outer_info, js_function, position);
            c"eval-global".p()
        } else {
            rt::dcheck!(position != NO_SOURCE_POSITION);
            self.eval_contextual.put(source, outer_info, js_function, position);
            c"eval-contextual".p()
        };
        if V8_FLAGS.log.to_value() {
            self.isolate().v8_file_logger().compilation_cache_event(c"put".p(), cache_type, js_function.shared());
        }
    }

    /// Associate the (source, flags) pair to the given regexp data.
    /// This may overwrite an existing mapping.
    pub unsafe fn put_regexp(
        &self,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        data: DirectHandle<RegExpData>,
    ) {
        self.reg_exp.put(original_source, flags, data);
    }

    /// Clear the cache - also used to initialize the cache at startup.
    pub unsafe fn clear(&self) {
        self.script.clear();
        self.eval_global.clear();
        self.eval_contextual.clear();
        self.reg_exp.clear();
    }

    /// GC support.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        self.script.iterate(v);
        self.eval_global.iterate(v);
        self.eval_contextual.iterate(v);
        self.reg_exp.iterate(v);
    }

    /// Notify the cache that a mark-sweep garbage collection is about to
    /// take place. This is used to retire entries from the cache to
    /// avoid keeping them alive too long without using them.
    pub unsafe fn mark_compact_prologue(&self) {
        // Drop SFI entries with flushed bytecode.
        self.script.age();
        self.eval_global.age();
        self.eval_contextual.age();
        // Drop entries in oldest generation.
        self.reg_exp.age();
    }

    /// Enable/disable compilation cache. Used by debugger to disable compilation
    /// cache during debugging so that eval and new scripts are always compiled.
    /// TODO(bmeurer, chromium:992277): The RegExp cache cannot be enabled and/or
    /// disabled, since it doesn't affect debugging. However ideally the other
    /// caches should also be always on, even in the presence of the debugger,
    /// but at this point there are too many unclear invariants, and so I decided
    /// to just fix the pressing performance problem for RegExp individually first.
    pub unsafe fn enable_script_and_eval(&self) { self.m().enabled_script_and_eval = true; }

    pub unsafe fn disable_script_and_eval(&self) {
        self.m().enabled_script_and_eval = false;
        self.clear();
    }
}
