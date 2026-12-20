// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-wrapper-cache-inl.h, src/wasm/wasm-wrapper-cache.cc, src/wasm/wasm-wrapper-cache.h

use crate::include::v8_internal::kNullAddress;
use crate::lib::__algorithm::sort::sort___wrap_iter_WasmCode_ptr_ptr;
use crate::lib::__atomic::atomic::{__Cr_atomic_d8969, __atomic_base_WasmCode_ptr_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{__hash_iterator, __hash_node, __hash_node_destructor};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{make_shared_usize_ref, shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__tree::{__tree_const_iterator_dbcb, __tree_iterator_d237, __tree_node_77c2};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::__vector::vector::vector_WasmCode_ptr;
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_usize_WasmCode_ptr,
};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __Cr_unordered_map_1adad, __hash_map_iterator, unordered_map_8abc, unordered_map_a457,
};
use crate::opaque::__hash_value_type;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_e82cf};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_VectorOf_T_256_c0fd9, base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::reloc_info::{RelocIteratorBase, WritableRelocInfo, WritableRelocIterator};
use crate::src::codegen::x64::assembler_x64::RelocInfo_kApplyMask;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::WasmCodePointer;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, StatsCounter};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::import_call_kind;
use crate::src::wasm::std_object_sizes::{ContentSize_40, ContentSize_46};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeAllocator, WasmCodeRefScope, WasmCode_Kind};
use crate::src::wasm::wasm_constants::kAnonymousFuncIndex;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_import_wrapper_cache::{
    ImportWrapperCacheKey, ImportWrapperCacheKey_Hash, WasmImportWrapperCache,
};
use crate::src::wasm::wasm_stack_wrapper_cache::{
    StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash, WasmStackEntryWrapperCache,
};
use crate::src::wasm::wasm_tier::{execution_tier, kNotForDebugging};

impl<CacheKey: Copy, T: Copy> WasmWrapperCache_ModificationScope<CacheKey, T> {
    pub unsafe fn AddWrapper(
        this: *mut Self,
        result: *mut WasmCompilationResult,
        kind: WasmCode_Kind,
        signature_hash: usize,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) -> *mut WasmCode {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // Equivalent of NativeModule::AddCode().
        let desc = &raw const (*result).code_desc;
        let code_space = WasmCodeAllocator::AllocateForWrapper(
            &raw mut (*(*this).cache_).code_allocator_,
            (*desc).instr_size as usize,
        );
        // Equivalent of NativeModule::AddCodeWithCodeSpace().
        let reloc_info = base_Vector_02473::<u8>::new_T_usize(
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
            rt::local!(jit_allocation, WritableJitAllocation);
            ThreadIsolation::RegisterJitAllocation(
                jit_allocation,
                code_space.begin() as usize,
                code_space.size(),
                thread_isolation_jit_allocation_type::kWasmCode,
                true,
            );
            let _jit_allocation = rt::guard(jit_allocation);
            WritableJitAllocation::CopyCode(jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            let delta: isize = rt::ptr_diff(code_space.begin(), (*desc).buffer);
            let code_start = code_space.begin() as usize;
            let constant_pool_start = code_start.wrapping_add(constant_pool_offset as usize);
            {
                rt::local!(it, WritableRelocIterator);
                WritableRelocIterator::ctor_Vector_u8(
                    it,
                    jit_allocation,
                    code_space,
                    reloc_info.to_Vector_const_u8_u8(),
                    constant_pool_start,
                    *RelocInfo_kApplyMask.p(),
                );
                while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                    // Wrappers should contain no direct calls to Wasm functions.
                    // Wrappers should not call builtins via a Wasm jump table.
                    WritableRelocInfo::apply(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        delta,
                    );
                    RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    );
                }
            }
            FlushInstructionCache_void_ptr(code_space.begin() as *mut rt::c_void, code_space.size());
            WritableJitAllocation::UpdateWasmCodePointer(
                jit_allocation,
                WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()),
                signature_hash,
            );
        }
        let frame_slot_count = (*result).frame_slot_count as i32;
        let ool_spill_count = (*result).ool_spill_count as i32;
        let frame_has_feedback_slot = false;
        // no NativeModule
        let p_1 = rt::operator_new(size_of::<WasmCode>()) as *mut WasmCode;
        WasmCode::ctor(
            p_1,
            std::ptr::null_mut::<NativeModule>(),
            kAnonymousFuncIndex,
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
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).trapping_instructions_data,
            )),
            reloc_info.to_Vector_const_u8_u8(),
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).source_positions,
            )),
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).inlining_positions,
            )),
            base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                &raw const (*result).deopt_data,
            )),
            kind,
            execution_tier::kNone,
            kNotForDebugging,
            signature_hash,
            /* effect handlers */ base_Vector_d161b::<u8>::new(),
            frame_has_feedback_slot,
        );
        let mut code = p_1;
        WasmCode::Validate(code);
        WasmWrapperHandle::set_code(wrapper_handle.op_arrow(), code);
        // As an optimization, we assume that wrappers are allocated in increasing
        // memory locations.
        let codes = &raw mut (*(*this).cache_).codes_;
        map_usize_WasmCode_ptr::emplace_hint_usize_WasmCode_ptr_ref(
            codes,
            __map_const_iterator::<__tree_const_iterator_dbcb>::__Cr_new_T_d1179(map_usize_WasmCode_ptr::end::<
                __tree_node_77c2,
            >(codes)),
            &mut WasmCode::instruction_start(code),
            &raw mut code,
        );
        code
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).guard_); }

    #[inline]
    pub unsafe fn new(cache: *mut WasmWrapperCache<CacheKey, T>) -> Self {
        Self { cache_: cache, guard_: LockGuard::<Mutex>::new(&raw mut (*cache).mutex_), _of: std::marker::PhantomData }
    }
}

impl<CacheKey: Copy, T: Copy> WasmWrapperCache<CacheKey, T> {
    pub unsafe fn LogForIsolate(this: *mut Self, isolate: *mut Isolate) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut begin_1 = map_usize_WasmCode_ptr::begin::<__tree_node_77c2>(&raw mut (*this).codes_);
        let end_1 = map_usize_WasmCode_ptr::end::<__tree_node_77c2>(&raw mut (*this).codes_);
        while __Cr_op_ne_T_T_c0603::<usize, *mut WasmCode, __tree_node_77c2>(begin_1, end_1) {
            let entry = __map_iterator::<__tree_iterator_d237>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair<usize, *mut WasmCode>;
            WasmCode::LogCode((*entry).second, isolate, rt::EMPTY.as_ptr(), -1); // No source URL, no ScriptId.
            __map_iterator::<__tree_iterator_d237>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn Free(this: *mut Self, wrappers: *mut vector_WasmCode_ptr)
    where
        __Cr_unique_ptr_b539b<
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
            __hash_node<
                __hash_value_type<CacheKey, weak_ptr<WasmWrapperHandle>>,
                pair<CacheKey, weak_ptr<WasmWrapperHandle>>,
            >,
        >: rt::Destroy,
    {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if map_usize_WasmCode_ptr::empty(&raw const (*this).codes_) || vector_WasmCode_ptr::empty(wrappers) {
            return;
        }
        // {WasmCodeAllocator::FreeCode()} wants code objects to be sorted.
        sort___wrap_iter_WasmCode_ptr_ptr::<CacheKey>(
            vector_WasmCode_ptr::begin(wrappers),
            vector_WasmCode_ptr::end(wrappers),
            WasmWrapperCache_Free_Lambda::<CacheKey> { _empty: 0, _of: std::marker::PhantomData },
        );
        for wrapper in rt::values(vector_WasmCode_ptr::begin(wrappers).__i_, vector_WasmCode_ptr::end(wrappers).__i_) {
            map_usize_WasmCode_ptr::__Cr_erase_usize_ref_78e69(
                &raw mut (*this).codes_,
                &WasmCode::instruction_start(wrapper),
            );
        }
        let mut it =
            __Cr_unordered_map_1adad::<CacheKey, weak_ptr<WasmWrapperHandle>, T, __Cr_equal_to_7c429<CacheKey>>::begin(
                &raw mut (*this).entry_map_,
            );
        while !__Cr_op_eq_T_T_95895::<CacheKey, weak_ptr<WasmWrapperHandle>>(
            it,
            __Cr_unordered_map_1adad::<CacheKey, weak_ptr<WasmWrapperHandle>, T, __Cr_equal_to_7c429<CacheKey>>::end(
                &raw mut (*this).entry_map_,
            ),
        ) {
            if (*it.op_arrow()).second.expired() {
                it = __Cr_unordered_map_1adad::<CacheKey, weak_ptr<WasmWrapperHandle>, T, __Cr_equal_to_7c429<CacheKey>>::__Cr_erase_T_d10a5(&raw mut (*this).entry_map_, it);
            } else {
                __hash_map_iterator::<
                    __hash_iterator<
                        *mut __hash_node<
                            __hash_value_type<CacheKey, weak_ptr<WasmWrapperHandle>>,
                            pair<CacheKey, weak_ptr<WasmWrapperHandle>>,
                        >,
                    >,
                >::op_post_inc(&raw mut it, 0);
            }
        }
        WasmCodeAllocator::FreeCode(
            &raw mut (*this).code_allocator_,
            base_VectorOf_T_256_c0fd9::<*mut WasmCode>(wrappers).to_Vector_const_WasmCode_ptr_WasmCode_ptr(),
        );
        for wrapper in rt::values(vector_WasmCode_ptr::begin(wrappers).__i_, vector_WasmCode_ptr::end(wrappers).__i_) {
            if !wrapper.is_null() {
                WasmCode::dtor(wrapper);
                rt::operator_delete(wrapper as *mut rt::c_void);
            }
        }
        // Make sure nobody tries to access stale pointers.
        vector_WasmCode_ptr::__Cr_clear_b473f(wrappers);
    }

    pub unsafe fn Lookup(this: *const Self, pc: usize) -> *mut WasmCode {
        // This can be called from the disassembler via `code->MaybePrint()` in
        // `AddWrapper()` above, so we need a recursive mutex.
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut iter =
            map_usize_WasmCode_ptr::__Cr_upper_bound_usize_ref_const_e38b1(&raw const (*this).codes_, &raw const pc);
        if __Cr_op_eq_T_T_70eaf::<usize, *mut WasmCode, __tree_node_77c2>(
            iter,
            map_usize_WasmCode_ptr::begin_const::<__tree_node_77c2>(&raw const (*this).codes_),
        ) {
            return std::ptr::null_mut::<WasmCode>();
        }
        __map_const_iterator::<__tree_const_iterator_dbcb>::op_dec(&raw mut iter);
        let candidate =
            (*__map_const_iterator::<__tree_const_iterator_dbcb>::__Cr_op_arrow_const_d574b(&raw const iter)).second;
        if !WasmCode::contains(candidate, pc) {
            return std::ptr::null_mut::<WasmCode>();
        }
        WasmCodeRefScope::AddRef(candidate);
        // Note: this function is used for iterating the stack, where dying
        // code objects can still have their last few activations, so we
        // must return {candidate} even if {candidate->is_dying()}.
        candidate
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        size_of::<Self>()
            .wrapping_add(ContentSize_46::<CacheKey, weak_ptr<WasmWrapperHandle>, T>(&raw const (*this).entry_map_))
            .wrapping_add(ContentSize_40::<usize, *mut WasmCode>(&raw const (*this).codes_))
            .wrapping_add(
                DelayedCounterUpdates::EstimateCurrentMemoryConsumption(&raw const (*this).counter_updates_)
                    .wrapping_sub(size_of::<DelayedCounterUpdates>()),
            )
    }

    /// Call this from time to time (after creating / tiering up import wrappers)
    /// to publish delayed counter updates in the given isolate.
    #[inline]
    pub unsafe fn PublishCounterUpdates(this: *mut Self, isolate: *mut Isolate) {
        DelayedCounterUpdates::Publish(&raw mut (*this).counter_updates_, isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_Free_Lambda<CacheKey> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CacheKey>,
}

impl<CacheKey: Copy> WasmWrapperCache_Free_Lambda<CacheKey> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut WasmCode, b: *mut WasmCode) -> bool {
        WasmCode::instruction_start(a) < WasmCode::instruction_start(b)
    }
}

impl WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash> {
    pub unsafe fn GetCompiled(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: ImportWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
        let _cmp = base_CmpNEImpl_T_T_425_e82cf(cache_key.kind, import_call_kind::kWasmToJSFastApi);
        rt::check!(_cmp, V8_Fatal, c"cache_key.kind != ImportCallKind::kWasmToJSFastApi");
        let mut wrapper_handle = shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_2f63b();
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let it =
                unordered_map_a457::find_ImportWrapperCacheKey_ref(&raw mut (*this).entry_map_, &raw const cache_key);
            if !__Cr_op_eq_T_T_95895::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                it,
                unordered_map_a457::end(&raw mut (*this).entry_map_),
            ) {
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_op_assign_T_9eac1(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.op_arrow()).second)).0,
                );
                if wrapper_handle.__Cr_to_bool_const_8afed() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                    return shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(
                        &raw mut wrapper_handle,
                    );
                }
            }
        }
        rt::local!(parts, pair<WasmCompilationResult, WasmCode_Kind>);
        WasmImportWrapperCache::CompileWrapper(
            parts,
            this as *mut WasmImportWrapperCache,
            isolate,
            &raw const cache_key,
        );
        let _parts = rt::guard(parts);
        let result = __Cr_get_T_610_8d36b::<WasmCompilationResult, WasmCode_Kind>(parts);
        let code_kind = __Cr_get_T_610_04e97::<WasmCompilationResult, WasmCode_Kind>(parts);
        {
            rt::temp!(t_1, WasmCompilationResult);
            WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
            Self::CacheCompiledWrapper(
                this,
                isolate,
                t_1.live(),
                *code_kind,
                cache_key,
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle),
            )
        }
    }

    pub unsafe fn CacheCompiledWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        result: *mut WasmCompilationResult,
        code_kind: WasmCode_Kind,
        cache_key: ImportWrapperCacheKey,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let wasm_code: *mut WasmCode = {
            let mut cache_scope =
                WasmWrapperCache_ModificationScope::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::new(this);
            let _cache_scope = rt::guard(&raw mut cache_scope);
            if !wrapper_handle.__Cr_to_bool_const_8afed() {
                let it = unordered_map_a457::find_ImportWrapperCacheKey_ref(
                    &raw mut (*this).entry_map_,
                    &raw const cache_key,
                );
                if !__Cr_op_eq_T_T_95895::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                    it,
                    unordered_map_a457::end(&raw mut (*this).entry_map_),
                ) {
                    shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_op_assign_T_9eac1(
                        &raw mut wrapper_handle,
                        &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.op_arrow()).second)).0,
                    );
                }
            }
            if wrapper_handle.__Cr_to_bool_const_8afed() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                // There was a race and we have code now.
                return shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(
                    &raw mut wrapper_handle,
                );
            }
            if !wrapper_handle.__Cr_to_bool_const_8afed() {
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_op_assign_T_9eac1(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(make_shared_usize_ref(kNullAddress, CanonicalSig::signature_hash(cache_key.sig))).0,
                );
                weak_ptr::<WasmWrapperHandle>::op_assign_1228(
                    unordered_map_a457::op_index_ImportWrapperCacheKey_ref(
                        &raw mut (*this).entry_map_,
                        &raw const cache_key,
                    ),
                    wrapper_handle,
                );
            }
            {
                rt::temp!(t_1, WasmCompilationResult);
                WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
                WasmWrapperCache_ModificationScope::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::AddWrapper(
                    &raw mut cache_scope,
                    t_1.live(),
                    code_kind,
                    CanonicalSig::signature_hash(cache_key.sig),
                    shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle),
                )
            }
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        WasmCode::MaybePrint(wasm_code);
        if !isolate.is_null() {
            StatsCounter::Increment(
                Counters::wasm_generated_code_size(Isolate::counters(isolate)),
                WasmCode::instructions(wasm_code).length(),
            );
            StatsCounter::Increment(
                Counters::wasm_reloc_size(Isolate::counters(isolate)),
                WasmCode::reloc_info(wasm_code).length(),
            );
        }
        if WasmEngine::LogWrapperCode(GetWasmEngine(), wasm_code) && !isolate.is_null() {
            // Log the code immediately in the current isolate.
            WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), isolate);
        }
        shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle)
    }

    #[inline]
    pub unsafe fn wasm_ctor_a62c3(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_ImportWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeAllocator::ctor(&raw mut (*this).code_allocator_, &raw mut (*this).counter_updates_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).entry_map_ = unordered_map_a457::new();
        map_usize_WasmCode_ptr::ctor(&raw mut (*this).codes_);
        DelayedCounterUpdates::ctor(&raw mut (*this).counter_updates_);
    }

    #[inline]
    pub unsafe fn wasm_dtor_40a5d(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_ImportWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        DelayedCounterUpdates::dtor(&raw mut (*this).counter_updates_);
        map_usize_WasmCode_ptr::__Cr_dtor_d75ed(&raw mut (*this).codes_);
        unordered_map_a457::__Cr_dtor_c5739(&raw mut (*this).entry_map_);
        Mutex::dtor(&raw mut (*this).mutex_);
        WasmCodeAllocator::dtor(&raw mut (*this).code_allocator_);
    }
}

impl WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash> {
    pub unsafe fn GetCompiled_StackEntryWrapperCacheKey(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: StackEntryWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
        let mut wrapper_handle = shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_2f63b();
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let it = unordered_map_8abc::find_StackEntryWrapperCacheKey_ref(
                &raw mut (*this).entry_map_,
                &raw const cache_key,
            );
            if !__Cr_op_eq_T_T_95895::<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                it,
                unordered_map_8abc::end(&raw mut (*this).entry_map_),
            ) {
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_op_assign_T_9eac1(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.op_arrow()).second)).0,
                );
                if wrapper_handle.__Cr_to_bool_const_8afed() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                    return shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(
                        &raw mut wrapper_handle,
                    );
                }
            }
        }
        rt::local!(parts, pair<WasmCompilationResult, WasmCode_Kind>);
        WasmStackEntryWrapperCache::CompileWrapper(
            parts,
            this as *mut WasmStackEntryWrapperCache,
            isolate,
            &raw const cache_key,
        );
        let _parts = rt::guard(parts);
        let result = __Cr_get_T_610_8d36b::<WasmCompilationResult, WasmCode_Kind>(parts);
        let code_kind = __Cr_get_T_610_04e97::<WasmCompilationResult, WasmCode_Kind>(parts);
        {
            rt::temp!(t_1, WasmCompilationResult);
            WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
            Self::CacheCompiledWrapper_StackEntryWrapperCacheKey(
                this,
                isolate,
                t_1.live(),
                *code_kind,
                cache_key,
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle),
            )
        }
    }

    pub unsafe fn CacheCompiledWrapper_StackEntryWrapperCacheKey(
        this: *mut Self,
        isolate: *mut Isolate,
        result: *mut WasmCompilationResult,
        code_kind: WasmCode_Kind,
        cache_key: StackEntryWrapperCacheKey,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let wasm_code: *mut WasmCode = {
            let mut cache_scope = WasmWrapperCache_ModificationScope::<
                StackEntryWrapperCacheKey,
                StackEntryWrapperCacheKey_Hash,
            >::new(this);
            let _cache_scope = rt::guard(&raw mut cache_scope);
            if !wrapper_handle.__Cr_to_bool_const_8afed() {
                let it = unordered_map_8abc::find_StackEntryWrapperCacheKey_ref(
                    &raw mut (*this).entry_map_,
                    &raw const cache_key,
                );
                if !__Cr_op_eq_T_T_95895::<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                    it,
                    unordered_map_8abc::end(&raw mut (*this).entry_map_),
                ) {
                    shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_op_assign_T_9eac1(
                        &raw mut wrapper_handle,
                        &mut rt::scoped(weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.op_arrow()).second)).0,
                    );
                }
            }
            if wrapper_handle.__Cr_to_bool_const_8afed() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                // There was a race and we have code now.
                return shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(
                    &raw mut wrapper_handle,
                );
            }
            if !wrapper_handle.__Cr_to_bool_const_8afed() {
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_op_assign_T_9eac1(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(make_shared_usize_ref(kNullAddress, CanonicalSig::signature_hash(cache_key.sig))).0,
                );
                weak_ptr::<WasmWrapperHandle>::op_assign_1228(
                    unordered_map_8abc::op_index_StackEntryWrapperCacheKey_ref(
                        &raw mut (*this).entry_map_,
                        &raw const cache_key,
                    ),
                    wrapper_handle,
                );
            }
            {
                rt::temp!(t_1, WasmCompilationResult);
                WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
                WasmWrapperCache_ModificationScope::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::AddWrapper(&raw mut cache_scope, t_1.live(), code_kind, CanonicalSig::signature_hash(cache_key.sig), shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle))
            }
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        WasmCode::MaybePrint(wasm_code);
        if !isolate.is_null() {
            StatsCounter::Increment(
                Counters::wasm_generated_code_size(Isolate::counters(isolate)),
                WasmCode::instructions(wasm_code).length(),
            );
            StatsCounter::Increment(
                Counters::wasm_reloc_size(Isolate::counters(isolate)),
                WasmCode::reloc_info(wasm_code).length(),
            );
        }
        if WasmEngine::LogWrapperCode(GetWasmEngine(), wasm_code) && !isolate.is_null() {
            // Log the code immediately in the current isolate.
            WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), isolate);
        }
        shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle)
    }

    #[inline]
    pub unsafe fn wasm_ctor_63171(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_StackEntryWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeAllocator::ctor(&raw mut (*this).code_allocator_, &raw mut (*this).counter_updates_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).entry_map_ = unordered_map_8abc::new();
        map_usize_WasmCode_ptr::ctor(&raw mut (*this).codes_);
        DelayedCounterUpdates::ctor(&raw mut (*this).counter_updates_);
    }

    #[inline]
    pub unsafe fn wasm_dtor_db839(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_StackEntryWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        DelayedCounterUpdates::dtor(&raw mut (*this).counter_updates_);
        map_usize_WasmCode_ptr::__Cr_dtor_d75ed(&raw mut (*this).codes_);
        unordered_map_8abc::__Cr_dtor_c5739(&raw mut (*this).entry_map_);
        Mutex::dtor(&raw mut (*this).mutex_);
        WasmCodeAllocator::dtor(&raw mut (*this).code_allocator_);
    }
}

impl WasmWrapperHandle {
    pub unsafe fn set_code(this: *mut Self, code: *mut WasmCode) {
        // We're taking ownership of a WasmCode object that has just been allocated
        // and should have a refcount of 1.
        __atomic_base_WasmCode_ptr_0::store(&raw mut (*this).code_.base, code, memory_order_release);
    }
}

/// Implements a cache for import wrappers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_vtable<CacheKey, T> {
    pub CompileWrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCode_Kind>,
        *mut WasmWrapperCache<CacheKey, T>,
        *mut Isolate,
        *const CacheKey,
    ),
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache<CacheKey, T> {
    pub vptr: *const rt::Table,
    pub code_allocator_: WasmCodeAllocator,
    pub mutex_: Mutex,
    pub entry_map_: __Cr_unordered_map_1adad<CacheKey, weak_ptr<WasmWrapperHandle>, T, __Cr_equal_to_7c429<CacheKey>>,
    /// Lookup support. The map key is the instruction start address.
    pub codes_: map_usize_WasmCode_ptr,
    /// Since the cache is not owned by a single isolate, we store histogram
    /// samples and publish them in the next best isolate.
    pub counter_updates_: DelayedCounterUpdates,
    pub _of: std::marker::PhantomData<(CacheKey, T)>,
}

pub static WasmWrapperCache_ImportWrapperCacheKey_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCache_vtable<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmWrapperCache_vtable::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash> {
        CompileWrapper: |p0, p1, p2, p3| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static WasmWrapperCache_StackEntryWrapperCacheKey_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCache_vtable<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmWrapperCache_vtable::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash> {
        CompileWrapper: |p0, p1, p2, p3| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

/// Helper class to modify the cache under a lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_ModificationScope<CacheKey, T> {
    pub cache_: *mut WasmWrapperCache<CacheKey, T>,
    pub guard_: LockGuard<Mutex>,
    pub _of: std::marker::PhantomData<(CacheKey, T)>,
}

impl<CacheKey: Copy, T: Copy> rt::Destroy for WasmWrapperCache_ModificationScope<CacheKey, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmWrapperCache_ModificationScope<CacheKey, T>) {
        WasmWrapperCache_ModificationScope::<CacheKey, T>::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperHandle {
    pub code_pointer_: WasmCodePointer,
    pub code_: __Cr_atomic_d8969<*mut WasmCode>,
}

impl WasmWrapperHandle {
    #[inline]
    pub unsafe fn code_pointer(this: *const Self) -> WasmCodePointer { (*this).code_pointer_ }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *const WasmCode {
        __atomic_base_WasmCode_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).code_.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn has_code(this: *const Self) -> bool {
        !__atomic_base_WasmCode_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).code_.base,
            memory_order_acquire,
        )
        .is_null()
    }
}
