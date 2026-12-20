// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-wrapper-cache-inl.h, src/wasm/wasm-wrapper-cache.cc, src/wasm/wasm-wrapper-cache.h

use crate::experimental::redline::core_::tunable::Call;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp};
use crate::lib::atomic::{AtomicBaseWasmCode, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{__hash_iterator, __hash_node, __hash_node_destructor};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{MapWasmCodePtr, __map_const_iterator, __map_iterator, eq_tree_const_iterator, ne};
use crate::lib::memory::{allocator, make_shared_0_2, shared_ptr, unique_ptr_2, weak_ptr};
use crate::lib::tree::{TreeConstIteratorUsizeValueTypeWasmCodePtr, TreeIteratorWasmCodePtr, TreeNodeWasmCodePtr};
use crate::lib::unordered_map::{
    UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_map_iterator, eq, unordered_map,
};
use crate::lib::utility::pair;
use crate::lib::vector::VectorWasmCodePtrAllocator;
use crate::opaque::__hash_value_type;
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{RelocIteratorBase, WritableRelocInfo, WritableRelocIterator};
use crate::src::codegen::x64::assembler_x64::APPLY_MASK;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::WasmCodePointer;
use crate::src::copies::base::logging::cmp_ne_impl_import_call_kind;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, StatsCounter};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::ImportCallKind;
use crate::src::wasm::std_object_sizes::{content_size_map, content_size_map_2};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeAllocator, WasmCodeKind, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_import_wrapper_cache::{
    ImportWrapperCacheKey, ImportWrapperCacheKeyHash, WasmImportWrapperCache,
};
use crate::src::wasm::wasm_stack_wrapper_cache::{
    StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash, WasmStackEntryWrapperCache,
};
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};

/// Implements a cache for import wrappers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache<CacheKey, T = ImportWrapperCacheKeyHash> {
    pub vptr: *const rt::Table,
    pub code_allocator: WasmCodeAllocator,
    pub mutex: Mutex,
    pub entry_map: unordered_map<CacheKey, weak_ptr<WasmWrapperHandle>, T, equal_to<CacheKey>>,
    /// Lookup support. The map key is the instruction start address.
    pub codes: MapWasmCodePtr,
    /// Since the cache is not owned by a single isolate, we store histogram
    /// samples and publish them in the next best isolate.
    pub counter_updates: DelayedCounterUpdates,
    pub _of: std::marker::PhantomData<(CacheKey, T)>,
}

/// Helper class to modify the cache under a lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModificationScope<CacheKey, T = ImportWrapperCacheKeyHash> {
    pub cache: *mut WasmWrapperCache<CacheKey, T>,
    pub guard: LockGuard<Mutex>,
    pub _of: std::marker::PhantomData<(CacheKey, T)>,
}

impl<CacheKey: Copy, T: Copy> ModificationScope<CacheKey, T> {
    #[inline]
    pub unsafe fn new(cache: *mut WasmWrapperCache<CacheKey, T>) -> Self {
        Self { cache, guard: LockGuard::<Mutex>::new(&raw mut (*cache).mutex), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LockGuard::<Mutex>::destroy(&raw mut (*this).guard); }

    pub unsafe fn add_wrapper(
        this: *mut Self,
        result: *mut WasmCompilationResult,
        kind: WasmCodeKind,
        signature_hash: usize,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) -> *mut WasmCode {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // Equivalent of NativeModule::add_code().
        let desc = &raw const (*result).code_desc;
        let code_space = WasmCodeAllocator::allocate_for_wrapper(
            &raw mut (*(*this).cache).code_allocator,
            (*desc).instr_size as usize,
        );
        // Equivalent of NativeModule::add_code_with_code_space().
        let reloc_info = Vector::<u8>::with_data(
            (*desc).buffer.offset((*desc).buffer_size as isize).offset(((*desc).reloc_size as isize).wrapping_neg()),
            (*desc).reloc_size as usize,
        );
        // Contrary to the NativeModule, we don't track code size here, because we
        // have no source to attribute it to.
        let safepoint_table_offset: i32 =
            if (*desc).safepoint_table_size == 0 { 0 } else { (*desc).safepoint_table_offset };
        let handler_table_offset = (*desc).handler_table_offset;
        let constant_pool_offset = (*desc).constant_pool_offset;
        let code_comments_offset = (*desc).code_comments_offset;
        let jump_table_info_offset = (*desc).jump_table_info_offset;
        let instr_size = (*desc).instr_size;
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::register_jit_allocation(
                    code_space.begin() as usize,
                    code_space.size(),
                    JitAllocationType::WasmCode,
                    true
                )
            );
            WritableJitAllocation::copy_code(jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            let delta: isize = rt::ptr_diff(code_space.begin(), (*desc).buffer);
            let code_start = code_space.begin() as usize;
            let constant_pool_start = code_start.wrapping_add(constant_pool_offset as usize);
            {
                rt::local!(
                    it = WritableRelocIterator::construct_with_instructions(
                        jit_allocation,
                        code_space,
                        reloc_info.to_u8_vector(),
                        constant_pool_start,
                        *APPLY_MASK.p()
                    )
                );
                while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                    // Wrappers should contain no direct calls to Wasm functions.
                    // Wrappers should not call builtins via a Wasm jump table.
                    WritableRelocInfo::apply(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        delta,
                    );
                    RelocIteratorBase::<WritableRelocInfo>::next(it as *mut RelocIteratorBase<WritableRelocInfo>);
                }
            }
            flush_instruction_cache_void(code_space.begin() as *mut rt::c_void, code_space.size());
            WritableJitAllocation::update_wasm_code_pointer(
                jit_allocation,
                WasmWrapperHandle::code_pointer(wrapper_handle.arrow()),
                signature_hash,
            );
        }
        let frame_slot_count = (*result).frame_slot_count as i32;
        let ool_spill_count = (*result).ool_spill_count as i32;
        let frame_has_feedback_slot = false;
        // no NativeModule
        let p = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        WasmCode::construct(
            p,
            std::ptr::null_mut::<NativeModule>(),
            ANONYMOUS_FUNC_INDEX,
            code_space,
            frame_slot_count,
            ool_spill_count,
            (*result).tagged_parameter_slots,
            safepoint_table_offset,
            handler_table_offset,
            constant_pool_offset,
            code_comments_offset,
            jump_table_info_offset,
            instr_size,
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).trapping_instructions_data)),
            reloc_info.to_u8_vector(),
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).source_positions)),
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).inlining_positions)),
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*result).deopt_data)),
            kind,
            ExecutionTier::None,
            ForDebugging::NotForDebugging,
            signature_hash,
            /* effect handlers */ ConstVector::<u8>::new(),
            frame_has_feedback_slot,
        );
        let mut code = p;
        WasmCode::validate(code);
        WasmWrapperHandle::set_code(wrapper_handle.arrow(), code);
        // As an optimization, we assume that wrappers are allocated in increasing
        // memory locations.
        let codes = &raw mut (*(*this).cache).codes;
        MapWasmCodePtr::emplace_hint_wasm_code(
            codes,
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeWasmCodePtr>::from___value_type_tree_iterator(
                MapWasmCodePtr::end(codes),
            ),
            &mut WasmCode::instruction_start(code),
            &raw mut code,
        );
        code
    }
}

impl<CacheKey: Copy, T: Copy> rt::Destroy for ModificationScope<CacheKey, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModificationScope<CacheKey, T>) { ModificationScope::<CacheKey, T>::destroy(this) }
}

impl WasmWrapperCache<ImportWrapperCacheKey> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const WASM_WRAPPER_CACHE_IMPORT_WRAPPER_CACHE_KEY_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeAllocator::construct(&raw mut (*this).code_allocator, &raw mut (*this).counter_updates);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).entry_map = UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::new();
        MapWasmCodePtr::construct(&raw mut (*this).codes);
        DelayedCounterUpdates::construct(&raw mut (*this).counter_updates);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const WASM_WRAPPER_CACHE_IMPORT_WRAPPER_CACHE_KEY_VTABLE.0.0.slots as *const rt::Table;
        DelayedCounterUpdates::destroy(&raw mut (*this).counter_updates);
        MapWasmCodePtr::destroy_4::<allocator<TreeNodeWasmCodePtr>>(&raw mut (*this).codes);
        UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::destroy_2(&raw mut (*this).entry_map);
        Mutex::destroy(&raw mut (*this).mutex);
        WasmCodeAllocator::destroy(&raw mut (*this).code_allocator);
    }

    pub unsafe fn get_compiled(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: ImportWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle> {
        let _cmp = cmp_ne_impl_import_call_kind(cache_key.kind, ImportCallKind::WasmToJSFastApi);
        rt::check!(_cmp, v8_fatal, c"cache_key.kind != ImportCallKind::kWasmToJSFastApi");
        rt::scoped!(shared_ptr<WasmWrapperHandle>, wrapper_handle = <shared_ptr<WasmWrapperHandle>>::new());
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            let it = UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::find(
                &raw mut (*this).entry_map,
                &raw const cache_key,
            );
            if !eq::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                it,
                UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::end(&raw mut (*this).entry_map),
            ) {
                <shared_ptr<WasmWrapperHandle>>::assign_move(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.arrow()).second)).0,
                );
                if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.arrow()) {
                    return <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle);
                }
            }
        }
        rt::local!(parts, pair<WasmCompilationResult, WasmCodeKind>);
        WasmImportWrapperCache::compile_wrapper(
            parts,
            this as *mut WasmImportWrapperCache,
            isolate,
            &raw const cache_key,
        );
        let _parts = rt::guard(parts);
        let result = &raw mut (*parts).first;
        let code_kind = &raw mut (*parts).second;
        {
            rt::temp!(t, WasmCompilationResult);
            WasmCompilationResult::construct_move(t.p(), result);
            Self::cache_compiled_wrapper(
                this,
                isolate,
                t.live(),
                *code_kind,
                cache_key,
                <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
            )
        }
    }

    pub unsafe fn cache_compiled_wrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        result: *mut WasmCompilationResult,
        code_kind: WasmCodeKind,
        cache_key: ImportWrapperCacheKey,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) -> shared_ptr<WasmWrapperHandle> {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let wasm_code: *mut WasmCode = {
            rt::scoped!(
                ModificationScope<ImportWrapperCacheKey>,
                cache_scope = <ModificationScope<ImportWrapperCacheKey>>::new(this)
            );
            if !wrapper_handle.to_bool() {
                let it = UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::find(
                    &raw mut (*this).entry_map,
                    &raw const cache_key,
                );
                if !eq::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                    it,
                    UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::end(&raw mut (*this).entry_map),
                ) {
                    <shared_ptr<WasmWrapperHandle>>::assign_move(
                        &raw mut wrapper_handle,
                        &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.arrow()).second)).0,
                    );
                }
            }
            if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.arrow()) {
                // There was a race and we have code now.
                return <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle);
            }
            if !wrapper_handle.to_bool() {
                <shared_ptr<WasmWrapperHandle>>::assign_move(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(make_shared_0_2::<usize, usize, WasmWrapperHandle, *const usize, usize>(
                        NULL_ADDRESS,
                        CanonicalSig::signature_hash(cache_key.sig),
                    ))
                    .0,
                );
                weak_ptr::<WasmWrapperHandle>::assign(
                    UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::index(
                        &raw mut (*this).entry_map,
                        &raw const cache_key,
                    ),
                    wrapper_handle,
                );
            }
            {
                rt::temp!(t, WasmCompilationResult);
                WasmCompilationResult::construct_move(t.p(), result);
                <ModificationScope<ImportWrapperCacheKey>>::add_wrapper(
                    &raw mut cache_scope,
                    t.live(),
                    code_kind,
                    CanonicalSig::signature_hash(cache_key.sig),
                    <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
                )
            }
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        WasmCode::maybe_print(wasm_code);
        if !isolate.is_null() {
            StatsCounter::increment(
                Counters::wasm_generated_code_size(Isolate::counters(isolate)),
                WasmCode::instructions(wasm_code).length(),
            );
            StatsCounter::increment(
                Counters::wasm_reloc_size(Isolate::counters(isolate)),
                WasmCode::reloc_info(wasm_code).length(),
            );
        }
        if WasmEngine::log_wrapper_code(get_wasm_engine(), wasm_code) && !isolate.is_null() {
            // Log the code immediately in the current isolate.
            WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), isolate);
        }
        <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle)
    }
}

impl WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const WASM_WRAPPER_CACHE_STACK_ENTRY_WRAPPER_CACHE_KEY_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeAllocator::construct(&raw mut (*this).code_allocator, &raw mut (*this).counter_updates);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).entry_map = UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::new();
        MapWasmCodePtr::construct(&raw mut (*this).codes);
        DelayedCounterUpdates::construct(&raw mut (*this).counter_updates);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const WASM_WRAPPER_CACHE_STACK_ENTRY_WRAPPER_CACHE_KEY_VTABLE.0.0.slots as *const rt::Table;
        DelayedCounterUpdates::destroy(&raw mut (*this).counter_updates);
        MapWasmCodePtr::destroy_4::<allocator<TreeNodeWasmCodePtr>>(&raw mut (*this).codes);
        UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::destroy_2(&raw mut (*this).entry_map);
        Mutex::destroy(&raw mut (*this).mutex);
        WasmCodeAllocator::destroy(&raw mut (*this).code_allocator);
    }

    pub unsafe fn get_compiled(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: StackEntryWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle> {
        rt::scoped!(shared_ptr<WasmWrapperHandle>, wrapper_handle = <shared_ptr<WasmWrapperHandle>>::new());
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            let it = UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::find(
                &raw mut (*this).entry_map,
                &raw const cache_key,
            );
            if !eq::<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                it,
                UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::end(&raw mut (*this).entry_map),
            ) {
                <shared_ptr<WasmWrapperHandle>>::assign_move(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.arrow()).second)).0,
                );
                if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.arrow()) {
                    return <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle);
                }
            }
        }
        rt::local!(parts, pair<WasmCompilationResult, WasmCodeKind>);
        WasmStackEntryWrapperCache::compile_wrapper(
            parts,
            this as *mut WasmStackEntryWrapperCache,
            isolate,
            &raw const cache_key,
        );
        let _parts = rt::guard(parts);
        let result = &raw mut (*parts).first;
        let code_kind = &raw mut (*parts).second;
        {
            rt::temp!(t, WasmCompilationResult);
            WasmCompilationResult::construct_move(t.p(), result);
            Self::cache_compiled_wrapper(
                this,
                isolate,
                t.live(),
                *code_kind,
                cache_key,
                <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
            )
        }
    }

    pub unsafe fn cache_compiled_wrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        result: *mut WasmCompilationResult,
        code_kind: WasmCodeKind,
        cache_key: StackEntryWrapperCacheKey,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) -> shared_ptr<WasmWrapperHandle> {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let wasm_code: *mut WasmCode = {
            rt::scoped!(ModificationScope<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>, cache_scope = ModificationScope::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::new(this));
            if !wrapper_handle.to_bool() {
                let it = UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::find(
                    &raw mut (*this).entry_map,
                    &raw const cache_key,
                );
                if !eq::<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                    it,
                    UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::end(&raw mut (*this).entry_map),
                ) {
                    <shared_ptr<WasmWrapperHandle>>::assign_move(
                        &raw mut wrapper_handle,
                        &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.arrow()).second)).0,
                    );
                }
            }
            if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.arrow()) {
                // There was a race and we have code now.
                return <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle);
            }
            if !wrapper_handle.to_bool() {
                <shared_ptr<WasmWrapperHandle>>::assign_move(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(make_shared_0_2::<usize, usize, WasmWrapperHandle, *const usize, usize>(
                        NULL_ADDRESS,
                        CanonicalSig::signature_hash(cache_key.sig),
                    ))
                    .0,
                );
                weak_ptr::<WasmWrapperHandle>::assign(
                    UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::index(
                        &raw mut (*this).entry_map,
                        &raw const cache_key,
                    ),
                    wrapper_handle,
                );
            }
            {
                rt::temp!(t, WasmCompilationResult);
                WasmCompilationResult::construct_move(t.p(), result);
                ModificationScope::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::add_wrapper(
                    &raw mut cache_scope,
                    t.live(),
                    code_kind,
                    CanonicalSig::signature_hash(cache_key.sig),
                    <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
                )
            }
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        WasmCode::maybe_print(wasm_code);
        if !isolate.is_null() {
            StatsCounter::increment(
                Counters::wasm_generated_code_size(Isolate::counters(isolate)),
                WasmCode::instructions(wasm_code).length(),
            );
            StatsCounter::increment(
                Counters::wasm_reloc_size(Isolate::counters(isolate)),
                WasmCode::reloc_info(wasm_code).length(),
            );
        }
        if WasmEngine::log_wrapper_code(get_wasm_engine(), wasm_code) && !isolate.is_null() {
            // Log the code immediately in the current isolate.
            WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), isolate);
        }
        <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle)
    }
}

impl<CacheKey: Copy, T: Copy> WasmWrapperCache<CacheKey, T> {
    /// Call this from time to time (after creating / tiering up import wrappers)
    /// to publish delayed counter updates in the given isolate.
    #[inline]
    pub unsafe fn publish_counter_updates(this: *mut Self, isolate: *mut Isolate) {
        DelayedCounterUpdates::publish(&raw mut (*this).counter_updates, isolate);
    }

    pub unsafe fn log_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let mut begin = MapWasmCodePtr::begin(&raw mut (*this).codes);
        let end = MapWasmCodePtr::end(&raw mut (*this).codes);
        while ne::<usize, *mut WasmCode, TreeNodeWasmCodePtr>(begin, end) {
            let entry =
                __map_iterator::<TreeIteratorWasmCodePtr>::deref(&raw const begin) as *const pair<usize, *mut WasmCode>;
            WasmCode::log_code((*entry).second, isolate, rt::EMPTY.as_ptr(), -1); // No source URL, no script_id.
            __map_iterator::<TreeIteratorWasmCodePtr>::inc(&raw mut begin);
        }
    }

    pub unsafe fn free(this: *mut Self, wrappers: *mut VectorWasmCodePtrAllocator)
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<CacheKey, weak_ptr<WasmWrapperHandle>>,
                pair<CacheKey, weak_ptr<WasmWrapperHandle>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<CacheKey, weak_ptr<WasmWrapperHandle>>,
                        pair<CacheKey, weak_ptr<WasmWrapperHandle>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if MapWasmCodePtr::empty(&raw const (*this).codes) || VectorWasmCodePtrAllocator::empty(wrappers) {
            return;
        }
        // {WasmCodeAllocator::free_code()} wants code objects to be sorted.
        sort_with_comp::<
            __wrap_iter<*mut *mut WasmCode>,
            FreeClosure<CacheKey>,
            *mut *mut WasmCode,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut *mut WasmCode>>,
        >(
            VectorWasmCodePtrAllocator::begin(wrappers),
            VectorWasmCodePtrAllocator::end(wrappers),
            FreeClosure::<CacheKey> { _empty: 0, _of: std::marker::PhantomData },
        );
        for wrapper in
            rt::values(VectorWasmCodePtrAllocator::begin(wrappers).__i, VectorWasmCodePtrAllocator::end(wrappers).__i)
        {
            MapWasmCodePtr::erase_k(&raw mut (*this).codes, &WasmCode::instruction_start(wrapper));
        }
        let mut it = unordered_map::<CacheKey, weak_ptr<WasmWrapperHandle>, T, equal_to<CacheKey>>::begin(
            &raw mut (*this).entry_map,
        );
        while !eq::<CacheKey, weak_ptr<WasmWrapperHandle>>(
            it,
            unordered_map::<CacheKey, weak_ptr<WasmWrapperHandle>, T, equal_to<CacheKey>>::end(
                &raw mut (*this).entry_map,
            ),
        ) {
            if (*it.arrow()).second.expired() {
                it = unordered_map::<CacheKey, weak_ptr<WasmWrapperHandle>, T, equal_to<CacheKey>>::erase(
                    &raw mut (*this).entry_map,
                    it,
                );
            } else {
                __hash_map_iterator::<
                    __hash_iterator<
                        *mut __hash_node<
                            __hash_value_type<CacheKey, weak_ptr<WasmWrapperHandle>>,
                            pair<CacheKey, weak_ptr<WasmWrapperHandle>>,
                        >,
                    >,
                >::post_inc(&raw mut it, 0);
            }
        }
        WasmCodeAllocator::free_code(
            &raw mut (*this).code_allocator,
            vector_of::<VectorWasmCodePtrAllocator, *mut WasmCode>(wrappers).to_wasm_code_ptr_vector(),
        );
        for wrapper in
            rt::values(VectorWasmCodePtrAllocator::begin(wrappers).__i, VectorWasmCodePtrAllocator::end(wrappers).__i)
        {
            if !wrapper.is_null() {
                WasmCode::destroy(wrapper);
                rt::operator_delete(wrapper as *mut rt::c_void);
            }
        }
        // Make sure nobody tries to access stale pointers.
        VectorWasmCodePtrAllocator::clear(wrappers);
    }

    pub unsafe fn lookup(this: *const Self, pc: usize) -> *mut WasmCode {
        // This can be called from the disassembler via `code->maybe_print()` in
        // `add_wrapper()` above, so we need a recursive mutex.
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        let mut iter =
            MapWasmCodePtr::upper_bound_const::<TreeNodeWasmCodePtr, ()>(&raw const (*this).codes, &raw const pc);
        if eq_tree_const_iterator::<usize, *mut WasmCode, TreeNodeWasmCodePtr>(
            iter,
            MapWasmCodePtr::begin_const(&raw const (*this).codes),
        ) {
            return std::ptr::null_mut::<WasmCode>();
        }
        __map_const_iterator::<TreeConstIteratorUsizeValueTypeWasmCodePtr>::dec(&raw mut iter);
        let candidate =
            (*__map_const_iterator::<TreeConstIteratorUsizeValueTypeWasmCodePtr>::arrow(&raw const iter)).second;
        if !WasmCode::contains(candidate, pc) {
            return std::ptr::null_mut::<WasmCode>();
        }
        WasmCodeRefScope::add_ref(candidate);
        // Note: this function is used for iterating the stack, where dying
        // code objects can still have their last few activations, so we
        // must return {candidate} even if {candidate->is_dying()}.
        candidate
    }

    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        size_of::<Self>()
            .wrapping_add(content_size_map_2::<CacheKey, weak_ptr<WasmWrapperHandle>, T>(&raw const (*this).entry_map))
            .wrapping_add(content_size_map::<usize, *mut WasmCode>(&raw const (*this).codes))
            .wrapping_add(
                DelayedCounterUpdates::estimate_current_memory_consumption(&raw const (*this).counter_updates)
                    .wrapping_sub(size_of::<DelayedCounterUpdates>()),
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_2<CacheKey, T = ImportWrapperCacheKeyHash> {
    pub compile_wrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCodeKind>,
        *mut WasmWrapperCache<CacheKey, T>,
        *mut Isolate,
        *const CacheKey,
    ),
    pub _of: std::marker::PhantomData<T>,
}

pub static WASM_WRAPPER_CACHE_IMPORT_WRAPPER_CACHE_KEY_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCache_2<ImportWrapperCacheKey>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmWrapperCache_2::<ImportWrapperCacheKey, ImportWrapperCacheKeyHash> {
        compile_wrapper: |p0, p1, p2, p3| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static WASM_WRAPPER_CACHE_STACK_ENTRY_WRAPPER_CACHE_KEY_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCache_2<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmWrapperCache_2::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash> {
        compile_wrapper: |p0, p1, p2, p3| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperHandle {
    pub code_pointer: WasmCodePointer,
    pub code: AtomicPtr<*mut WasmCode>,
}

impl WasmWrapperHandle {
    #[inline]
    pub unsafe fn code_pointer(this: *const Self) -> WasmCodePointer { (*this).code_pointer }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *const WasmCode {
        AtomicBaseWasmCode::load(&raw const (*this).code.base, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn has_code(this: *const Self) -> bool {
        !AtomicBaseWasmCode::load(&raw const (*this).code.base, MEMORY_ORDER_ACQUIRE).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeClosure<CacheKey> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CacheKey>,
}

impl<CacheKey: Copy> FreeClosure<CacheKey> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut WasmCode, b: *mut WasmCode) -> bool {
        WasmCode::instruction_start(a) < WasmCode::instruction_start(b)
    }
}

impl<CacheKey: Copy> Call<*mut WasmCode, *mut WasmCode, bool> for FreeClosure<CacheKey> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *mut WasmCode, b: *mut WasmCode) -> bool {
        FreeClosure::<CacheKey>::call(this, a, b)
    }
}

impl WasmWrapperHandle {
    pub unsafe fn set_code(this: *mut Self, code: *mut WasmCode) {
        // We're taking ownership of a WasmCode object that has just been allocated
        // and should have a refcount of 1.
        AtomicBaseWasmCode::store(&raw mut (*this).code.base, code, MEMORY_ORDER_RELEASE);
    }
}
