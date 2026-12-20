// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-wrapper-cache-inl.h, src/wasm/wasm-wrapper-cache.cc, src/wasm/wasm-wrapper-cache.h

use crate::include::v8_internal::kNullAddress_;
use crate::lib::__algorithm::sort::{sort_5054, sort_f64d};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__memory::shared_ptr::{make_shared_6fcd, shared_ptr_WasmWrapperHandle, weak_ptr_WasmWrapperHandle};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::unique_array::UniqueArray_u8;
use crate::src::base::vector::{
    Vector_const_u8, Vector_u8, base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_e90ce,
};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::reloc_info::{RelocIteratorBase_WritableRelocInfo, WritableRelocInfo, WritableRelocIterator};
use crate::src::codegen::x64::assembler_x64::RelocInfo_kApplyMask;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::WasmCodePointer;
use crate::src::copies::base::logging::CmpNEImpl_ImportCallKind_ImportCallKind;
use crate::src::copies::lib::__atomic::atomic::{__atomic_base_WasmCode_ptr_0, atomic_WasmCode_ptr};
use crate::src::copies::lib::__utility::pair::{
    get_0_WasmCompilationResult_Kind, get_1_WasmCompilationResult_Kind, pair_WasmCompilationResult_Kind,
    pair_const_usize_WasmCode_ptr,
};
use crate::src::copies::lib::__vector::vector::vector_WasmCode_ptr;
use crate::src::copies::lib::map::{
    __map_const_iterator_9acb, __map_iterator_af26, map_usize_WasmCode_ptr, op_eq___map_const_iterator_9acb_ref,
    op_ne___map_iterator_af26_ref,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_0d47, __hash_map_iterator_ec4b, op_eq___hash_map_iterator_0d47_ref,
    op_eq___hash_map_iterator_ec4b_ref, unordered_map_8abc, unordered_map_a457,
};
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, StatsCounter};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::import_call_kind;
use crate::src::wasm::std_object_sizes::{ContentSize_aa9f, ContentSize_bf32, ContentSize_usize_WasmCode_ptr};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeAllocator, WasmCodeRefScope, WasmCode_Kind};
use crate::src::wasm::wasm_constants::kAnonymousFuncIndex;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, WasmImportWrapperCache};
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, WasmStackEntryWrapperCache};
use crate::src::wasm::wasm_tier::{execution_tier, kNotForDebugging};

impl WasmWrapperCache_ImportWrapperCacheKey_ModificationScope {
    pub unsafe fn AddWrapper(
        this: *mut Self,
        result: *mut WasmCompilationResult,
        kind: WasmCode_Kind,
        signature_hash: usize,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    ) -> *mut WasmCode {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // Equivalent of NativeModule::AddCode().
        let desc: *const CodeDesc = &raw const (*result).code_desc;
        let code_space = WasmCodeAllocator::AllocateForWrapper(
            &raw mut (*(*this).cache_).code_allocator_,
            (*desc).instr_size as usize,
        );
        // Equivalent of NativeModule::AddCodeWithCodeSpace().
        let reloc_info = Vector_u8::new_u8_ptr(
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
            let mut jit_allocation = rt::room!(WritableJitAllocation);
            ThreadIsolation::RegisterJitAllocation(
                &raw mut jit_allocation,
                code_space.begin() as usize,
                code_space.size(),
                thread_isolation_jit_allocation_type::kWasmCode,
                true,
            );
            let _jit_allocation = rt::guard(&raw mut jit_allocation);
            WritableJitAllocation::CopyCode(&raw mut jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            let delta: isize = rt::ptr_diff(code_space.begin(), (*desc).buffer);
            let code_start = code_space.begin() as usize;
            let constant_pool_start: usize = code_start.wrapping_add(constant_pool_offset as usize);
            {
                let mut it = rt::room!(WritableRelocIterator);
                WritableRelocIterator::ctor_Vector_u8(
                    &raw mut it,
                    &raw mut jit_allocation,
                    code_space,
                    reloc_info.to_Vector_const_u8_u8(),
                    constant_pool_start,
                    *RelocInfo_kApplyMask.p(),
                );
                while !RelocIteratorBase_WritableRelocInfo::done(&raw const it.base) {
                    WritableRelocInfo::apply(RelocIteratorBase_WritableRelocInfo::rinfo(&raw mut it.base), delta);
                    RelocIteratorBase_WritableRelocInfo::next(&raw mut it.base);
                }
            }
            FlushInstructionCache_void_ptr(code_space.begin() as *mut rt::c_void, code_space.size());
            WritableJitAllocation::UpdateWasmCodePointer(
                &raw mut jit_allocation,
                WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()),
                signature_hash,
            );
        }
        let frame_slot_count = (*result).frame_slot_count as i32;
        let ool_spill_count = (*result).ool_spill_count as i32;
        let frame_has_feedback_slot: bool = false;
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
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(
                &raw const (*result).trapping_instructions_data,
            )),
            reloc_info.to_Vector_const_u8_u8(),
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(
                &raw const (*result).source_positions,
            )),
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(
                &raw const (*result).inlining_positions,
            )),
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(&raw const (*result).deopt_data)),
            kind,
            execution_tier::kNone,
            kNotForDebugging,
            signature_hash,
            Vector_const_u8::new(),
            frame_has_feedback_slot,
        );
        let mut code: *mut WasmCode = p_1;
        WasmCode::Validate(code);
        WasmWrapperHandle::set_code(wrapper_handle.op_arrow(), code);
        // As an optimization, we assume that wrappers are allocated in increasing
        // memory locations.
        let codes: *mut map_usize_WasmCode_ptr = &raw mut (*(*this).cache_).codes_;
        map_usize_WasmCode_ptr::emplace_hint_usize_WasmCode_ptr_ref(
            codes,
            __map_const_iterator_9acb::new(map_usize_WasmCode_ptr::end(codes)),
            &mut WasmCode::instruction_start(code),
            &raw mut code,
        );
        code
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope {
    pub unsafe fn AddWrapper(
        this: *mut Self,
        result: *mut WasmCompilationResult,
        kind: WasmCode_Kind,
        signature_hash: usize,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    ) -> *mut WasmCode {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // Equivalent of NativeModule::AddCode().
        let desc: *const CodeDesc = &raw const (*result).code_desc;
        let code_space = WasmCodeAllocator::AllocateForWrapper(
            &raw mut (*(*this).cache_).code_allocator_,
            (*desc).instr_size as usize,
        );
        // Equivalent of NativeModule::AddCodeWithCodeSpace().
        let reloc_info = Vector_u8::new_u8_ptr(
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
            let mut jit_allocation = rt::room!(WritableJitAllocation);
            ThreadIsolation::RegisterJitAllocation(
                &raw mut jit_allocation,
                code_space.begin() as usize,
                code_space.size(),
                thread_isolation_jit_allocation_type::kWasmCode,
                true,
            );
            let _jit_allocation = rt::guard(&raw mut jit_allocation);
            WritableJitAllocation::CopyCode(&raw mut jit_allocation, 0, (*desc).buffer, (*desc).instr_size as usize);
            let delta: isize = rt::ptr_diff(code_space.begin(), (*desc).buffer);
            let code_start = code_space.begin() as usize;
            let constant_pool_start: usize = code_start.wrapping_add(constant_pool_offset as usize);
            {
                let mut it = rt::room!(WritableRelocIterator);
                WritableRelocIterator::ctor_Vector_u8(
                    &raw mut it,
                    &raw mut jit_allocation,
                    code_space,
                    reloc_info.to_Vector_const_u8_u8(),
                    constant_pool_start,
                    *RelocInfo_kApplyMask.p(),
                );
                while !RelocIteratorBase_WritableRelocInfo::done(&raw const it.base) {
                    WritableRelocInfo::apply(RelocIteratorBase_WritableRelocInfo::rinfo(&raw mut it.base), delta);
                    RelocIteratorBase_WritableRelocInfo::next(&raw mut it.base);
                }
            }
            FlushInstructionCache_void_ptr(code_space.begin() as *mut rt::c_void, code_space.size());
            WritableJitAllocation::UpdateWasmCodePointer(
                &raw mut jit_allocation,
                WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()),
                signature_hash,
            );
        }
        let frame_slot_count = (*result).frame_slot_count as i32;
        let ool_spill_count = (*result).ool_spill_count as i32;
        let frame_has_feedback_slot: bool = false;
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
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(
                &raw const (*result).trapping_instructions_data,
            )),
            reloc_info.to_Vector_const_u8_u8(),
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(
                &raw const (*result).source_positions,
            )),
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(
                &raw const (*result).inlining_positions,
            )),
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(&raw const (*result).deopt_data)),
            kind,
            execution_tier::kNone,
            kNotForDebugging,
            signature_hash,
            Vector_const_u8::new(),
            frame_has_feedback_slot,
        );
        let mut code: *mut WasmCode = p_1;
        WasmCode::Validate(code);
        WasmWrapperHandle::set_code(wrapper_handle.op_arrow(), code);
        // As an optimization, we assume that wrappers are allocated in increasing
        // memory locations.
        let codes: *mut map_usize_WasmCode_ptr = &raw mut (*(*this).cache_).codes_;
        map_usize_WasmCode_ptr::emplace_hint_usize_WasmCode_ptr_ref(
            codes,
            __map_const_iterator_9acb::new(map_usize_WasmCode_ptr::end(codes)),
            &mut WasmCode::instruction_start(code),
            &raw mut code,
        );
        code
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    pub unsafe fn LogForIsolate(this: *mut Self, isolate: *mut Isolate) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut begin_1 = map_usize_WasmCode_ptr::begin(&raw mut (*this).codes_);
        let end_1 = map_usize_WasmCode_ptr::end(&raw mut (*this).codes_);
        while op_ne___map_iterator_af26_ref(begin_1, end_1) {
            let entry: *const pair_const_usize_WasmCode_ptr = __map_iterator_af26::op_deref(&raw const begin_1);
            WasmCode::LogCode((*entry).second, isolate, rt::EMPTY.as_ptr(), -1);
            __map_iterator_af26::op_inc(&raw mut begin_1);
        }
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    pub unsafe fn LogForIsolate(this: *mut Self, isolate: *mut Isolate) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut begin_1 = map_usize_WasmCode_ptr::begin(&raw mut (*this).codes_);
        let end_1 = map_usize_WasmCode_ptr::end(&raw mut (*this).codes_);
        while op_ne___map_iterator_af26_ref(begin_1, end_1) {
            let entry: *const pair_const_usize_WasmCode_ptr = __map_iterator_af26::op_deref(&raw const begin_1);
            WasmCode::LogCode((*entry).second, isolate, rt::EMPTY.as_ptr(), -1);
            __map_iterator_af26::op_inc(&raw mut begin_1);
        }
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    pub unsafe fn Free(this: *mut Self, wrappers: *mut vector_WasmCode_ptr) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if map_usize_WasmCode_ptr::empty(&raw const (*this).codes_) || vector_WasmCode_ptr::empty(wrappers) {
            return;
        }
        // {WasmCodeAllocator::FreeCode()} wants code objects to be sorted.
        sort_f64d(
            vector_WasmCode_ptr::begin(wrappers),
            vector_WasmCode_ptr::end(wrappers),
            WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda { _empty: 0 },
        );
        for wrapper in rt::values(vector_WasmCode_ptr::begin(wrappers).__i_, vector_WasmCode_ptr::end(wrappers).__i_) {
            map_usize_WasmCode_ptr::erase(&raw mut (*this).codes_, &WasmCode::instruction_start(wrapper));
        }
        let mut it = unordered_map_a457::begin(&raw mut (*this).entry_map_);
        while !op_eq___hash_map_iterator_0d47_ref(it, unordered_map_a457::end(&raw mut (*this).entry_map_)) {
            if (*it.op_arrow()).second.expired() {
                it = unordered_map_a457::erase(&raw mut (*this).entry_map_, it);
            } else {
                __hash_map_iterator_0d47::op_post_inc(&raw mut it, 0);
            }
        }
        WasmCodeAllocator::FreeCode(
            &raw mut (*this).code_allocator_,
            base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_e90ce(wrappers)
                .to_Vector_const_WasmCode_ptr_WasmCode_ptr(),
        );
        for wrapper in rt::values(vector_WasmCode_ptr::begin(wrappers).__i_, vector_WasmCode_ptr::end(wrappers).__i_) {
            if !wrapper.is_null() {
                WasmCode::dtor(wrapper);
                rt::operator_delete(wrapper as *mut rt::c_void);
            }
        }
        // Make sure nobody tries to access stale pointers.
        vector_WasmCode_ptr::clear(wrappers);
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    pub unsafe fn Free(this: *mut Self, wrappers: *mut vector_WasmCode_ptr) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if map_usize_WasmCode_ptr::empty(&raw const (*this).codes_) || vector_WasmCode_ptr::empty(wrappers) {
            return;
        }
        // {WasmCodeAllocator::FreeCode()} wants code objects to be sorted.
        sort_5054(
            vector_WasmCode_ptr::begin(wrappers),
            vector_WasmCode_ptr::end(wrappers),
            WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda { _empty: 0 },
        );
        for wrapper in rt::values(vector_WasmCode_ptr::begin(wrappers).__i_, vector_WasmCode_ptr::end(wrappers).__i_) {
            map_usize_WasmCode_ptr::erase(&raw mut (*this).codes_, &WasmCode::instruction_start(wrapper));
        }
        let mut it = unordered_map_8abc::begin(&raw mut (*this).entry_map_);
        while !op_eq___hash_map_iterator_ec4b_ref(it, unordered_map_8abc::end(&raw mut (*this).entry_map_)) {
            if (*it.op_arrow()).second.expired() {
                it = unordered_map_8abc::erase(&raw mut (*this).entry_map_, it);
            } else {
                __hash_map_iterator_ec4b::op_post_inc(&raw mut it, 0);
            }
        }
        WasmCodeAllocator::FreeCode(
            &raw mut (*this).code_allocator_,
            base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_e90ce(wrappers)
                .to_Vector_const_WasmCode_ptr_WasmCode_ptr(),
        );
        for wrapper in rt::values(vector_WasmCode_ptr::begin(wrappers).__i_, vector_WasmCode_ptr::end(wrappers).__i_) {
            if !wrapper.is_null() {
                WasmCode::dtor(wrapper);
                rt::operator_delete(wrapper as *mut rt::c_void);
            }
        }
        // Make sure nobody tries to access stale pointers.
        vector_WasmCode_ptr::clear(wrappers);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda {
    pub _empty: u8,
}

impl WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut WasmCode, b: *mut WasmCode) -> bool {
        WasmCode::instruction_start(a) < WasmCode::instruction_start(b)
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut WasmCode, b: *mut WasmCode) -> bool {
        WasmCode::instruction_start(a) < WasmCode::instruction_start(b)
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    pub unsafe fn GetCompiled(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: ImportWrapperCacheKey,
    ) -> shared_ptr_WasmWrapperHandle {
        let _cmp = CmpNEImpl_ImportCallKind_ImportCallKind(cache_key.kind, import_call_kind::kWasmToJSFastApi);
        rt::check!(_cmp, V8_Fatal, c"cache_key.kind != ImportCallKind::kWasmToJSFastApi");
        let mut wrapper_handle = shared_ptr_WasmWrapperHandle::new();
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            let it = unordered_map_a457::find(&raw mut (*this).entry_map_, &raw const cache_key);
            if !op_eq___hash_map_iterator_0d47_ref(it, unordered_map_a457::end(&raw mut (*this).entry_map_)) {
                shared_ptr_WasmWrapperHandle::op_assign(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(weak_ptr_WasmWrapperHandle::lock(&raw const (*it.op_arrow()).second)).0,
                );
                if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                    return shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                        &raw mut wrapper_handle,
                    );
                }
            }
        }
        rt::large!(parts, pair_WasmCompilationResult_Kind);
        WasmImportWrapperCache::CompileWrapper(
            parts,
            this as *mut WasmImportWrapperCache,
            isolate,
            &raw const cache_key,
        );
        let unused_ = rt::guard(parts);
        let result: *mut WasmCompilationResult = get_0_WasmCompilationResult_Kind(parts);
        let code_kind: *mut WasmCode_Kind = get_1_WasmCompilationResult_Kind(parts);
        {
            rt::large_temp!(t_1, WasmCompilationResult);
            WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
            Self::CacheCompiledWrapper(
                this,
                isolate,
                t_1.live(),
                *code_kind,
                cache_key,
                shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(wrapper_handle),
            )
        }
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    pub unsafe fn GetCompiled(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: StackEntryWrapperCacheKey,
    ) -> shared_ptr_WasmWrapperHandle {
        let mut wrapper_handle = shared_ptr_WasmWrapperHandle::new();
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            let it = unordered_map_8abc::find(&raw mut (*this).entry_map_, &raw const cache_key);
            if !op_eq___hash_map_iterator_ec4b_ref(it, unordered_map_8abc::end(&raw mut (*this).entry_map_)) {
                shared_ptr_WasmWrapperHandle::op_assign(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(weak_ptr_WasmWrapperHandle::lock(&raw const (*it.op_arrow()).second)).0,
                );
                if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                    return shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                        &raw mut wrapper_handle,
                    );
                }
            }
        }
        rt::large!(parts, pair_WasmCompilationResult_Kind);
        WasmStackEntryWrapperCache::CompileWrapper(
            parts,
            this as *mut WasmStackEntryWrapperCache,
            isolate,
            &raw const cache_key,
        );
        let unused_ = rt::guard(parts);
        let result: *mut WasmCompilationResult = get_0_WasmCompilationResult_Kind(parts);
        let code_kind: *mut WasmCode_Kind = get_1_WasmCompilationResult_Kind(parts);
        {
            rt::large_temp!(t_1, WasmCompilationResult);
            WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
            Self::CacheCompiledWrapper(
                this,
                isolate,
                t_1.live(),
                *code_kind,
                cache_key,
                shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(wrapper_handle),
            )
        }
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    pub unsafe fn CacheCompiledWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        result: *mut WasmCompilationResult,
        code_kind: WasmCode_Kind,
        cache_key: ImportWrapperCacheKey,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    ) -> shared_ptr_WasmWrapperHandle {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let mut wasm_code = std::ptr::null_mut::<WasmCode>();
        {
            let mut cache_scope = WasmWrapperCache_ImportWrapperCacheKey_ModificationScope::new(this);
            let _cache_scope = rt::guard(&raw mut cache_scope);
            if !wrapper_handle.to_bool() {
                let it = unordered_map_a457::find(&raw mut (*this).entry_map_, &raw const cache_key);
                if !op_eq___hash_map_iterator_0d47_ref(it, unordered_map_a457::end(&raw mut (*this).entry_map_)) {
                    shared_ptr_WasmWrapperHandle::op_assign(
                        &raw mut wrapper_handle,
                        &mut rt::scoped(weak_ptr_WasmWrapperHandle::lock(&raw const (*it.op_arrow()).second)).0,
                    );
                }
            }
            if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                // There was a race and we have code now.
                return shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                    &raw mut wrapper_handle,
                );
            }
            if !wrapper_handle.to_bool() {
                shared_ptr_WasmWrapperHandle::op_assign(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(make_shared_6fcd(
                        kNullAddress_.p(),
                        &mut CanonicalSig::signature_hash(cache_key.sig),
                    ))
                    .0,
                );
                weak_ptr_WasmWrapperHandle::op_assign_WasmWrapperHandle_0(
                    unordered_map_a457::op_index(&raw mut (*this).entry_map_, &raw const cache_key),
                    wrapper_handle,
                );
            }
            {
                rt::large_temp!(t_1, WasmCompilationResult);
                WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
                wasm_code = WasmWrapperCache_ImportWrapperCacheKey_ModificationScope::AddWrapper(
                    &raw mut cache_scope,
                    t_1.live(),
                    code_kind,
                    CanonicalSig::signature_hash(cache_key.sig),
                    shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(wrapper_handle),
                );
            }
        }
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
        shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle)
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    pub unsafe fn CacheCompiledWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        result: *mut WasmCompilationResult,
        code_kind: WasmCode_Kind,
        cache_key: StackEntryWrapperCacheKey,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    ) -> shared_ptr_WasmWrapperHandle {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let mut wasm_code = std::ptr::null_mut::<WasmCode>();
        {
            let mut cache_scope = WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope::new(this);
            let _cache_scope = rt::guard(&raw mut cache_scope);
            if !wrapper_handle.to_bool() {
                let it = unordered_map_8abc::find(&raw mut (*this).entry_map_, &raw const cache_key);
                if !op_eq___hash_map_iterator_ec4b_ref(it, unordered_map_8abc::end(&raw mut (*this).entry_map_)) {
                    shared_ptr_WasmWrapperHandle::op_assign(
                        &raw mut wrapper_handle,
                        &mut rt::scoped(weak_ptr_WasmWrapperHandle::lock(&raw const (*it.op_arrow()).second)).0,
                    );
                }
            }
            if wrapper_handle.to_bool() && WasmWrapperHandle::has_code(wrapper_handle.op_arrow()) {
                // There was a race and we have code now.
                return shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                    &raw mut wrapper_handle,
                );
            }
            if !wrapper_handle.to_bool() {
                shared_ptr_WasmWrapperHandle::op_assign(
                    &raw mut wrapper_handle,
                    &mut rt::scoped(make_shared_6fcd(
                        kNullAddress_.p(),
                        &mut CanonicalSig::signature_hash(cache_key.sig),
                    ))
                    .0,
                );
                weak_ptr_WasmWrapperHandle::op_assign_WasmWrapperHandle_0(
                    unordered_map_8abc::op_index(&raw mut (*this).entry_map_, &raw const cache_key),
                    wrapper_handle,
                );
            }
            {
                rt::large_temp!(t_1, WasmCompilationResult);
                WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
                wasm_code = WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope::AddWrapper(
                    &raw mut cache_scope,
                    t_1.live(),
                    code_kind,
                    CanonicalSig::signature_hash(cache_key.sig),
                    shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(wrapper_handle),
                );
            }
        }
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
        shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle)
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    pub unsafe fn Lookup(this: *const Self, pc: usize) -> *mut WasmCode {
        // This can be called from the disassembler via `code->MaybePrint()` in
        // `AddWrapper()` above, so we need a recursive mutex.
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut iter = map_usize_WasmCode_ptr::upper_bound(&raw const (*this).codes_, &raw const pc);
        if op_eq___map_const_iterator_9acb_ref(iter, map_usize_WasmCode_ptr::begin_const(&raw const (*this).codes_)) {
            return std::ptr::null_mut::<WasmCode>();
        }
        __map_const_iterator_9acb::op_dec(&raw mut iter);
        let candidate = (*__map_const_iterator_9acb::op_arrow(&raw const iter)).second;
        if !WasmCode::contains(candidate, pc) {
            return std::ptr::null_mut::<WasmCode>();
        }
        WasmCodeRefScope::AddRef(candidate);
        // Note: this function is used for iterating the stack, where dying
        // code objects can still have their last few activations, so we
        // must return {candidate} even if {candidate->is_dying()}.
        candidate
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    pub unsafe fn Lookup(this: *const Self, pc: usize) -> *mut WasmCode {
        // This can be called from the disassembler via `code->MaybePrint()` in
        // `AddWrapper()` above, so we need a recursive mutex.
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let mut iter = map_usize_WasmCode_ptr::upper_bound(&raw const (*this).codes_, &raw const pc);
        if op_eq___map_const_iterator_9acb_ref(iter, map_usize_WasmCode_ptr::begin_const(&raw const (*this).codes_)) {
            return std::ptr::null_mut::<WasmCode>();
        }
        __map_const_iterator_9acb::op_dec(&raw mut iter);
        let candidate = (*__map_const_iterator_9acb::op_arrow(&raw const iter)).second;
        if !WasmCode::contains(candidate, pc) {
            return std::ptr::null_mut::<WasmCode>();
        }
        WasmCodeRefScope::AddRef(candidate);
        // Note: this function is used for iterating the stack, where dying
        // code objects can still have their last few activations, so we
        // must return {candidate} even if {candidate->is_dying()}.
        candidate
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        size_of::<Self>()
            .wrapping_add(ContentSize_aa9f(&raw const (*this).entry_map_))
            .wrapping_add(ContentSize_usize_WasmCode_ptr(&raw const (*this).codes_))
            .wrapping_add(
                DelayedCounterUpdates::EstimateCurrentMemoryConsumption(&raw const (*this).counter_updates_)
                    .wrapping_sub(size_of::<DelayedCounterUpdates>()),
            )
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        size_of::<Self>()
            .wrapping_add(ContentSize_bf32(&raw const (*this).entry_map_))
            .wrapping_add(ContentSize_usize_WasmCode_ptr(&raw const (*this).codes_))
            .wrapping_add(
                DelayedCounterUpdates::EstimateCurrentMemoryConsumption(&raw const (*this).counter_updates_)
                    .wrapping_sub(size_of::<DelayedCounterUpdates>()),
            )
    }
}

impl WasmWrapperHandle {
    pub unsafe fn set_code(this: *mut Self, code: *mut WasmCode) {
        // We're taking ownership of a WasmCode object that has just been allocated
        // and should have a refcount of 1.
        __atomic_base_WasmCode_ptr_0::store(&raw mut (*this).code_.base, code, memory_order_release);
    }
}

// Implements a cache for import wrappers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_ImportWrapperCacheKey_vtable {
    pub CompileWrapper: unsafe fn(
        *mut pair_WasmCompilationResult_Kind,
        *mut WasmWrapperCache_ImportWrapperCacheKey,
        *mut Isolate,
        *const ImportWrapperCacheKey,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_ImportWrapperCacheKey {
    pub vptr: *const rt::Table,
    pub code_allocator_: WasmCodeAllocator,
    pub mutex_: Mutex,
    pub entry_map_: unordered_map_a457,
    // Lookup support. The map key is the instruction start address.
    pub codes_: map_usize_WasmCode_ptr,
    // Since the cache is not owned by a single isolate, we store histogram
    // samples and publish them in the next best isolate.
    pub counter_updates_: DelayedCounterUpdates,
}

pub static WasmWrapperCache_ImportWrapperCacheKey_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCache_ImportWrapperCacheKey_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmWrapperCache_ImportWrapperCacheKey_vtable { CompileWrapper: |p0, p1, p2, p3| rt::pure_virtual() },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_StackEntryWrapperCacheKey_vtable {
    pub CompileWrapper: unsafe fn(
        *mut pair_WasmCompilationResult_Kind,
        *mut WasmWrapperCache_StackEntryWrapperCacheKey,
        *mut Isolate,
        *const StackEntryWrapperCacheKey,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_StackEntryWrapperCacheKey {
    pub vptr: *const rt::Table,
    pub code_allocator_: WasmCodeAllocator,
    pub mutex_: Mutex,
    pub entry_map_: unordered_map_8abc,
    // Lookup support. The map key is the instruction start address.
    pub codes_: map_usize_WasmCode_ptr,
    // Since the cache is not owned by a single isolate, we store histogram
    // samples and publish them in the next best isolate.
    pub counter_updates_: DelayedCounterUpdates,
}

pub static WasmWrapperCache_StackEntryWrapperCacheKey_VTABLE: rt::Const<(
    rt::VTable<WasmWrapperCache_StackEntryWrapperCacheKey_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmWrapperCache_StackEntryWrapperCacheKey_vtable { CompileWrapper: |p0, p1, p2, p3| rt::pure_virtual() },
},));

// Helper class to modify the cache under a lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_ImportWrapperCacheKey_ModificationScope {
    pub cache_: *mut WasmWrapperCache_ImportWrapperCacheKey,
    pub guard_: MutexGuard,
}

impl rt::Destroy for WasmWrapperCache_ImportWrapperCacheKey_ModificationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmWrapperCache_ImportWrapperCacheKey_ModificationScope) {
        WasmWrapperCache_ImportWrapperCacheKey_ModificationScope::dtor(this)
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey_ModificationScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutexGuard::dtor(&raw mut (*this).guard_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope {
    pub cache_: *mut WasmWrapperCache_StackEntryWrapperCacheKey,
    pub guard_: MutexGuard,
}

impl rt::Destroy for WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope) {
        WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope::dtor(this)
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutexGuard::dtor(&raw mut (*this).guard_); }
}

impl WasmWrapperCache_ImportWrapperCacheKey_ModificationScope {
    #[inline]
    pub unsafe fn new(cache: *mut WasmWrapperCache_ImportWrapperCacheKey) -> Self {
        Self { cache_: cache, guard_: MutexGuard::new(&raw mut (*cache).mutex_) }
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey_ModificationScope {
    #[inline]
    pub unsafe fn new(cache: *mut WasmWrapperCache_StackEntryWrapperCacheKey) -> Self {
        Self { cache_: cache, guard_: MutexGuard::new(&raw mut (*cache).mutex_) }
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_ImportWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeAllocator::ctor(&raw mut (*this).code_allocator_, &raw mut (*this).counter_updates_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).entry_map_ = unordered_map_a457::new();
        map_usize_WasmCode_ptr::ctor(&raw mut (*this).codes_);
        DelayedCounterUpdates::ctor(&raw mut (*this).counter_updates_);
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_StackEntryWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeAllocator::ctor(&raw mut (*this).code_allocator_, &raw mut (*this).counter_updates_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).entry_map_ = unordered_map_8abc::new();
        map_usize_WasmCode_ptr::ctor(&raw mut (*this).codes_);
        DelayedCounterUpdates::ctor(&raw mut (*this).counter_updates_);
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_ImportWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        DelayedCounterUpdates::dtor(&raw mut (*this).counter_updates_);
        map_usize_WasmCode_ptr::dtor(&raw mut (*this).codes_);
        unordered_map_a457::dtor(&raw mut (*this).entry_map_);
        Mutex::dtor(&raw mut (*this).mutex_);
        WasmCodeAllocator::dtor(&raw mut (*this).code_allocator_);
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const WasmWrapperCache_StackEntryWrapperCacheKey_VTABLE.0.0.slots as *const rt::Table;
        DelayedCounterUpdates::dtor(&raw mut (*this).counter_updates_);
        map_usize_WasmCode_ptr::dtor(&raw mut (*this).codes_);
        unordered_map_8abc::dtor(&raw mut (*this).entry_map_);
        Mutex::dtor(&raw mut (*this).mutex_);
        WasmCodeAllocator::dtor(&raw mut (*this).code_allocator_);
    }
}

impl WasmWrapperCache_ImportWrapperCacheKey {
    // Call this from time to time (after creating / tiering up import wrappers)
    // to publish delayed counter updates in the given isolate.
    #[inline]
    pub unsafe fn PublishCounterUpdates(this: *mut Self, isolate: *mut Isolate) {
        DelayedCounterUpdates::Publish(&raw mut (*this).counter_updates_, isolate);
    }
}

impl WasmWrapperCache_StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn PublishCounterUpdates(this: *mut Self, isolate: *mut Isolate) {
        DelayedCounterUpdates::Publish(&raw mut (*this).counter_updates_, isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperHandle {
    pub code_pointer_: WasmCodePointer,
    pub code_: atomic_WasmCode_ptr,
}

impl WasmWrapperHandle {
    #[inline]
    pub unsafe fn code_pointer(this: *const Self) -> WasmCodePointer { (*this).code_pointer_ }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *const WasmCode {
        __atomic_base_WasmCode_ptr_0::load(&raw const (*this).code_.base, memory_order_acquire)
    }

    #[inline]
    pub unsafe fn has_code(this: *const Self) -> bool {
        !__atomic_base_WasmCode_ptr_0::load(&raw const (*this).code_.base, memory_order_acquire).is_null()
    }
}
