// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-wrapper-cache-inl.h, src/wasm/wasm-wrapper-cache.cc, src/wasm/wasm-wrapper-cache.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp_2};
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{MapConstIteratorWasmCodePtr, MapWasmCodePtr, eq_tree_const_iterator, ne};
use crate::lib::memory::{allocator, make_shared_with_2_args, shared_ptr, unique_ptr_2, weak_ptr};
use crate::lib::tree::TreeNodeWasmCode;
use crate::lib::unordered_map::{
    UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, eq, unordered_map,
};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::opaque::__hash_value_type;
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::WritableRelocIterator;
use crate::src::codegen::x64::assembler_x64::APPLY_MASK;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::WasmCodePointer;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::DelayedCounterUpdates;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::ImportCallKind;
use crate::src::wasm::std_object_sizes::{content_size_map, content_size_map_2};
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeAllocator, WasmCodeKind, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::ANONYMOUS_FUNC_INDEX;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_import_wrapper_cache::{
    ImportWrapperCacheKey, ImportWrapperCacheKeyHash, WasmImportWrapperCache,
};
use crate::src::wasm::wasm_stack_wrapper_cache::{
    StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash, WasmStackEntryWrapperCache,
};
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};
use rt::{Place as _, Ptr, Text as _};

/// Implements a cache for import wrappers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache<CacheKey, T = ImportWrapperCacheKeyHash> {
    pub vptr: Ptr<rt::Table>,
    pub code_allocator: WasmCodeAllocator,
    pub mutex: Mutex,
    pub entry_map: unordered_map<CacheKey, weak_ptr<WasmWrapperHandle>, T, equal_to<CacheKey>>,
    /// Lookup support. The map key is the instruction start address.
    pub codes: MapWasmCodePtr,
    /// Since the cache is not owned by a single isolate, we store histogram
    /// samples and publish them in the next best isolate.
    pub counter_updates: DelayedCounterUpdates,
    pub _of: PhantomData<(CacheKey, T)>,
}

/// Helper class to modify the cache under a lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModificationScope<CacheKey, T = ImportWrapperCacheKeyHash> {
    pub cache: Ptr<WasmWrapperCache<CacheKey, T>>,
    pub guard: MutexGuard,
    pub _of: PhantomData<(CacheKey, T)>,
}

impl<CacheKey: Copy, T: Copy> ModificationScope<CacheKey, T> {
    #[inline]
    pub unsafe fn new(cache: Ptr<WasmWrapperCache<CacheKey, T>>) -> Self {
        Self { cache, guard: MutexGuard::new(cache.mutex.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.guard.destroy(); }

    pub unsafe fn add_wrapper(
        &self,
        result: Ptr<WasmCompilationResult>,
        kind: WasmCodeKind,
        signature_hash: usize,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) -> Ptr<WasmCode> {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        // DCHECK_NOT_NULL(wrapper_handle);
        // Equivalent of NativeModule::add_code().
        let desc = result.code_desc.p();
        let code_space = self.cache.code_allocator.allocate_for_wrapper(desc.instr_size as usize);
        // Equivalent of NativeModule::add_code_with_code_space().
        let reloc_info = Vector::with_data(
            desc.buffer.offset(desc.buffer_size as isize).offset((desc.reloc_size as isize).wrapping_neg()),
            desc.reloc_size as usize,
        );
        // Contrary to the NativeModule, we don't track code size here, because we
        // have no source to attribute it to.
        let safepoint_table_offset: i32 = if desc.safepoint_table_size == 0 { 0 } else { desc.safepoint_table_offset };
        let handler_table_offset = desc.handler_table_offset;
        let constant_pool_offset = desc.constant_pool_offset;
        let code_comments_offset = desc.code_comments_offset;
        let jump_table_info_offset = desc.jump_table_info_offset;
        let instr_size = desc.instr_size;
        {
            rt::object!(
                WritableJitAllocation,
                jit_allocation = ThreadIsolation::register_jit_allocation(
                    code_space.begin().raw() as usize,
                    code_space.size(),
                    JitAllocationType::WasmCode,
                    true
                )
            );
            jit_allocation.copy_code(0, desc.buffer, desc.instr_size as usize);
            let delta: isize = rt::ptr_diff(code_space.begin(), desc.buffer);
            let code_start = code_space.begin().raw() as usize;
            let constant_pool_start = code_start.wrapping_add(constant_pool_offset as usize);
            {
                rt::local!(
                    it = WritableRelocIterator::construct_with_instructions(
                        jit_allocation,
                        code_space,
                        reloc_info.to_vector(),
                        constant_pool_start,
                        *APPLY_MASK.p()
                    )
                );
                while !it.done() {
                    // Wrappers should contain no direct calls to Wasm functions.
                    // DCHECK(!RelocInfo::is_wasm_call(it.rinfo()->rmode()));
                    // Wrappers should not call builtins via a Wasm jump table.
                    // DCHECK(!RelocInfo::is_wasm_stub_call(it.rinfo()->rmode()));
                    it.rinfo().apply(delta);
                    it.next();
                }
            }
            flush_instruction_cache_void(code_space.begin().cast(), code_space.size());
            jit_allocation.update_wasm_code_pointer(wrapper_handle.code_pointer(), signature_hash);
        }
        let frame_slot_count = result.frame_slot_count as i32;
        let ool_spill_count = result.ool_spill_count as i32;
        let frame_has_feedback_slot = false;
        // no NativeModule
        let p = rt::operator_new(size_of::<WasmCode>()).cast::<WasmCode>();
        p.construct(
            Ptr::null(),
            ANONYMOUS_FUNC_INDEX,
            code_space,
            frame_slot_count,
            ool_spill_count,
            result.tagged_parameter_slots,
            safepoint_table_offset,
            handler_table_offset,
            constant_pool_offset,
            code_comments_offset,
            jump_table_info_offset,
            instr_size,
            Vector::from_span_2(result.trapping_instructions_data.as_span()),
            reloc_info.to_vector(),
            Vector::from_span_2(result.source_positions.as_span()),
            Vector::from_span_2(result.inlining_positions.as_span()),
            Vector::from_span_2(result.deopt_data.as_span()),
            kind,
            ExecutionTier::None,
            ForDebugging::NotForDebugging,
            signature_hash,
            /* effect handlers */ Vector::<u8>::new(),
            frame_has_feedback_slot,
        );
        let mut code = p;
        code.validate();
        wrapper_handle.set_code(code);
        // As an optimization, we assume that wrappers are allocated in increasing
        // memory locations.
        let codes = self.cache.codes.p();
        codes.emplace_hint_wasm_code(
            MapConstIteratorWasmCodePtr::from___value_type_tree_iterator(codes.end_mut()),
            Ptr::to(&mut code.instruction_start()),
            code.p(),
        );
        code
    }
}

impl<CacheKey: Copy, T: Copy> rt::Destroy for ModificationScope<CacheKey, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModificationScope<CacheKey, T>) { ModificationScope::<CacheKey, T>::destroy(&*this) }
}

impl WasmWrapperCache<ImportWrapperCacheKey> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_WRAPPER_CACHE_IMPORT_WRAPPER_CACHE_KEY_VTABLE));
        self.code_allocator.construct(self.counter_updates.p());
        self.mutex.construct();
        self.m().entry_map = UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::new();
        self.codes.construct();
        self.counter_updates.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_WRAPPER_CACHE_IMPORT_WRAPPER_CACHE_KEY_VTABLE));
        self.counter_updates.destroy();
        self.codes.destroy_3::<allocator<TreeNodeWasmCode>>();
        self.entry_map.destroy();
        self.mutex.destroy();
        self.code_allocator.destroy();
    }

    pub unsafe fn get_compiled(
        &self,
        isolate: Ptr<Isolate>,
        cache_key: ImportWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle> {
        let _cmp = !matches!(cache_key.kind, ImportCallKind::WasmToJSFastApi);
        rt::check!(_cmp, v8_fatal, c"cache_key.kind != ImportCallKind::kWasmToJSFastApi");
        // DCHECK(!v8_flags.wasm_jitless);
        rt::scoped!(shared_ptr<WasmWrapperHandle>, wrapper_handle = <shared_ptr<WasmWrapperHandle>>::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            let it = self.entry_map.find_mut(cache_key.p());
            if !eq(it, self.entry_map.end_mut()) {
                wrapper_handle.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0));
                if wrapper_handle.to_bool() && wrapper_handle.has_code() {
                    return shared_ptr::new_move(wrapper_handle.p());
                }
            }
        }
        rt::local!(parts, pair<WasmCompilationResult, WasmCodeKind>);
        self.p().cast::<WasmImportWrapperCache>().compile_wrapper(parts, isolate, cache_key.p());
        let _parts = rt::guard(parts);
        let result = parts.first.p();
        let code_kind = parts.second.p();
        rt::object!(t = WasmCompilationResult::construct_move(result));
        self.cache_compiled_wrapper(isolate, t, *code_kind, cache_key, shared_ptr::new_copy(wrapper_handle))
    }

    pub unsafe fn cache_compiled_wrapper(
        &self,
        isolate: Ptr<Isolate>,
        result: Ptr<WasmCompilationResult>,
        code_kind: WasmCodeKind,
        cache_key: ImportWrapperCacheKey,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) -> shared_ptr<WasmWrapperHandle> {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        let wasm_code: Ptr<WasmCode> = {
            rt::scoped!(ModificationScope<ImportWrapperCacheKey>, cache_scope = ModificationScope::new(self.p()));
            if !wrapper_handle.to_bool() {
                let it = self.entry_map.find_mut(cache_key.p());
                if !eq(it, self.entry_map.end_mut()) {
                    wrapper_handle.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0));
                }
            }
            if wrapper_handle.to_bool() && wrapper_handle.has_code() {
                // There was a race and we have code now.
                return shared_ptr::new_move(wrapper_handle.p());
            }
            if !wrapper_handle.to_bool() {
                wrapper_handle.assign_move(Ptr::to(
                    &mut rt::scoped(make_shared_with_2_args::<WasmWrapperHandle, _, _, _, _>(
                        NULL_ADDRESS,
                        cache_key.sig.signature_hash(),
                    ))
                    .0,
                ));
                self.entry_map.index_copy(cache_key.p()).assign(wrapper_handle);
            }
            rt::object!(t = WasmCompilationResult::construct_move(result));
            cache_scope.add_wrapper(t, code_kind, cache_key.sig.signature_hash(), shared_ptr::new_copy(wrapper_handle))
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        wasm_code.maybe_print();
        if !isolate.is_null() {
            isolate.counters().wasm_generated_code_size().increment(wasm_code.instructions().length());
            isolate.counters().wasm_reloc_size().increment(wasm_code.reloc_info().length());
        }
        if get_wasm_engine().log_wrapper_code(wasm_code) && !isolate.is_null() {
            // Log the code immediately in the current isolate.
            get_wasm_engine().log_outstanding_codes_for_isolate(isolate);
        }
        shared_ptr::new_move(wrapper_handle.p())
    }
}

impl WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_WRAPPER_CACHE_STACK_ENTRY_WRAPPER_CACHE_KEY_VTABLE));
        self.code_allocator.construct(self.counter_updates.p());
        self.mutex.construct();
        self.m().entry_map = UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::new();
        self.codes.construct();
        self.counter_updates.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_WRAPPER_CACHE_STACK_ENTRY_WRAPPER_CACHE_KEY_VTABLE));
        self.counter_updates.destroy();
        self.codes.destroy_3::<allocator<TreeNodeWasmCode>>();
        self.entry_map.destroy();
        self.mutex.destroy();
        self.code_allocator.destroy();
    }

    pub unsafe fn get_compiled(
        &self,
        isolate: Ptr<Isolate>,
        cache_key: StackEntryWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle> {
        // DCHECK(!v8_flags.wasm_jitless);
        rt::scoped!(shared_ptr<WasmWrapperHandle>, wrapper_handle = <shared_ptr<WasmWrapperHandle>>::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            let it = self.entry_map.find_mut_stack_entry_wrapper_cache_key(cache_key.p());
            if !eq(it, self.entry_map.end_mut()) {
                wrapper_handle.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0));
                if wrapper_handle.to_bool() && wrapper_handle.has_code() {
                    return shared_ptr::new_move(wrapper_handle.p());
                }
            }
        }
        rt::local!(parts, pair<WasmCompilationResult, WasmCodeKind>);
        self.p().cast::<WasmStackEntryWrapperCache>().compile_wrapper(parts, isolate, cache_key.p());
        let _parts = rt::guard(parts);
        let result = parts.first.p();
        let code_kind = parts.second.p();
        rt::object!(t = WasmCompilationResult::construct_move(result));
        self.cache_compiled_wrapper(isolate, t, *code_kind, cache_key, shared_ptr::new_copy(wrapper_handle))
    }

    pub unsafe fn cache_compiled_wrapper(
        &self,
        isolate: Ptr<Isolate>,
        result: Ptr<WasmCompilationResult>,
        code_kind: WasmCodeKind,
        cache_key: StackEntryWrapperCacheKey,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle>,
    ) -> shared_ptr<WasmWrapperHandle> {
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        let wasm_code: Ptr<WasmCode> = {
            rt::scoped!(ModificationScope<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>, cache_scope = ModificationScope::new(self.p()));
            if !wrapper_handle.to_bool() {
                let it = self.entry_map.find_mut_stack_entry_wrapper_cache_key(cache_key.p());
                if !eq(it, self.entry_map.end_mut()) {
                    wrapper_handle.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0));
                }
            }
            if wrapper_handle.to_bool() && wrapper_handle.has_code() {
                // There was a race and we have code now.
                return shared_ptr::new_move(wrapper_handle.p());
            }
            if !wrapper_handle.to_bool() {
                wrapper_handle.assign_move(Ptr::to(
                    &mut rt::scoped(make_shared_with_2_args::<WasmWrapperHandle, _, _, _, _>(
                        NULL_ADDRESS,
                        cache_key.sig.signature_hash(),
                    ))
                    .0,
                ));
                self.entry_map.index_copy(cache_key.p()).assign(wrapper_handle);
            }
            rt::object!(t = WasmCompilationResult::construct_move(result));
            cache_scope.add_wrapper(t, code_kind, cache_key.sig.signature_hash(), shared_ptr::new_copy(wrapper_handle))
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        wasm_code.maybe_print();
        if !isolate.is_null() {
            isolate.counters().wasm_generated_code_size().increment(wasm_code.instructions().length());
            isolate.counters().wasm_reloc_size().increment(wasm_code.reloc_info().length());
        }
        if get_wasm_engine().log_wrapper_code(wasm_code) && !isolate.is_null() {
            // Log the code immediately in the current isolate.
            get_wasm_engine().log_outstanding_codes_for_isolate(isolate);
        }
        shared_ptr::new_move(wrapper_handle.p())
    }
}

impl<CacheKey: Copy, T: Copy> WasmWrapperCache<CacheKey, T> {
    /// Call this from time to time (after creating / tiering up import wrappers)
    /// to publish delayed counter updates in the given isolate.
    #[inline]
    pub unsafe fn publish_counter_updates(&self, isolate: Ptr<Isolate>) { self.counter_updates.publish(isolate); }

    pub unsafe fn log_for_isolate(&self, isolate: Ptr<Isolate>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let begin = self.codes.begin_mut();
        let end = self.codes.end_mut();
        while ne(begin, end) {
            let entry = begin.deref();
            entry.second.log_code(isolate, Ptr::new(rt::EMPTY.as_ptr()), -1); // No source URL, no script_id.
            begin.inc();
        }
    }

    pub unsafe fn free(&self, wrappers: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>)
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
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.codes.empty() || wrappers.empty() {
            return;
        }
        // {WasmCodeAllocator::free_code()} wants code objects to be sorted.
        sort_with_comp_2::<_, Ptr<WasmCode>, Ptr<Ptr<WasmCode>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<WasmCode>>>>>(
            wrappers.begin_mut(),
            wrappers.end_mut(),
            |a: Ptr<WasmCode>, b: Ptr<WasmCode>| a.instruction_start() < b.instruction_start(),
        );
        for wrapper in rt::values(wrappers.begin_mut().__i, wrappers.end_mut().__i) {
            self.codes.erase_value::<TreeNodeWasmCode, allocator<TreeNodeWasmCode>>(Ptr::to(
                &mut wrapper.instruction_start(),
            ));
        }
        let mut it = self.entry_map.begin_mut();
        while !eq(it, self.entry_map.end_mut()) {
            if it.second.expired() {
                it = self.entry_map.erase(it);
            } else {
                it.post_inc(0);
            }
        }
        self.code_allocator.free_code(vector_of(wrappers).to_vector());
        for wrapper in rt::values(wrappers.begin_mut().__i, wrappers.end_mut().__i) {
            if !wrapper.is_null() {
                wrapper.destroy();
                rt::operator_delete(wrapper.cast::<rt::c_void>());
            }
        }
        // Make sure nobody tries to access stale pointers.
        wrappers.clear();
    }

    pub unsafe fn lookup(&self, pc: usize) -> Ptr<WasmCode> {
        // This can be called from the disassembler via `code->maybe_print()` in
        // `add_wrapper()` above, so we need a recursive mutex.
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let iter = self.codes.upper_bound::<TreeNodeWasmCode>(pc.p());
        if eq_tree_const_iterator(iter, self.codes.begin()) {
            return Ptr::null();
        }
        iter.dec();
        let candidate = iter.second;
        // DCHECK_EQ(candidate->instruction_start(), iter->first);
        if !candidate.contains(pc) {
            return Ptr::null();
        }
        WasmCodeRefScope::add_ref(candidate);
        // Note: this function is used for iterating the stack, where dying
        // code objects can still have their last few activations, so we
        // must return {candidate} even if {candidate->is_dying()}.
        candidate
    }

    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        size_of::<Self>()
            .wrapping_add(content_size_map_2(self.entry_map.p()))
            .wrapping_add(content_size_map(self.codes.p()))
            .wrapping_add(
                self.counter_updates
                    .estimate_current_memory_consumption()
                    .wrapping_sub(size_of::<DelayedCounterUpdates>()),
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCacheVtable<CacheKey, T = ImportWrapperCacheKeyHash> {
    pub compile_wrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCodeKind>,
        *mut WasmWrapperCache<CacheKey, T>,
        *mut Isolate,
        *const CacheKey,
    ),
    pub _of: PhantomData<T>,
}

pub static WASM_WRAPPER_CACHE_IMPORT_WRAPPER_CACHE_KEY_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCacheVtable<ImportWrapperCacheKey>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmWrapperCacheVtable::<ImportWrapperCacheKey, ImportWrapperCacheKeyHash> {
        compile_wrapper: |p0, p1, p2, p3| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static WASM_WRAPPER_CACHE_STACK_ENTRY_WRAPPER_CACHE_KEY_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCacheVtable<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmWrapperCacheVtable::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash> {
        compile_wrapper: |p0, p1, p2, p3| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperHandle {
    pub code_pointer: WasmCodePointer,
    pub code: AtomicPtr<Ptr<WasmCode>>,
}

impl WasmWrapperHandle {
    #[inline]
    pub unsafe fn code_pointer(&self) -> WasmCodePointer { self.code_pointer }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<WasmCode> { self.code.load(MEMORY_ORDER_ACQUIRE) }

    #[inline]
    pub unsafe fn has_code(&self) -> bool { !self.code.load(MEMORY_ORDER_ACQUIRE).is_null() }

    pub unsafe fn set_code(&self, code: Ptr<WasmCode>) {
        // We're taking ownership of a WasmCode object that has just been allocated
        // and should have a refcount of 1.
        rt::dcheck!(!self.has_code());
        self.code.store(code, MEMORY_ORDER_RELEASE);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_wrapper_cache.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
