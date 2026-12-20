// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{
    __Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_0783, __hash_const_iterator_092a,
    __hash_const_iterator_0cb0, __hash_const_iterator_3d6c, __hash_const_iterator_602c, __hash_const_iterator_8a8b,
    __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr, __hash_const_iterator___hash_node_i32_void_ptr_ptr,
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_const_iterator___hash_node_u32_void_ptr_ptr,
    __hash_const_iterator___hash_node_usize_void_ptr_ptr, __hash_const_iterator_d0c6, __hash_const_iterator_f3c8,
    __hash_const_iterator_f7d7, __hash_const_iterator_fc21, __hash_const_iterator_fe00, __hash_node,
    __hash_node_Handle_String__void_ptr, __hash_node_ab28, __hash_table_0965, __hash_table_1a95, __hash_table_4119,
    __hash_table_5439, __hash_table_5b9a, __hash_table_7358, __hash_table_9c60, __hash_table_9cb6,
    __hash_table_CanonicalGroup_c1c1, __hash_table_CodeEntry_ptr_0766, __hash_table_Handle_Module_e919,
    __hash_table_Handle_String__5826, __hash_table_Handle_String__624d, __hash_table_Node_ptr_5837,
    __hash_table_Node_ptr_ad7a, __hash_table_OpIndex_66dc, __hash_table_String16_63bc, __hash_table_Tagged_Object_07b9,
    __hash_table_a359, __hash_table_a9f8, __hash_table_b25b, __hash_table_const_Zone_ptr_c1a8, __hash_table_ff8a,
    __hash_table_i32_hash_i32_f592, __hash_table_string_e946, __hash_table_u32_hash_u32_9f31,
    __hash_table_usize_hash_usize_091a,
};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__utility::pair::{pair, pair_3045, pair_8031, pair_a9ec, pair_d290, pair_d5ad, pair_f591};
use crate::lib::string::string;
use crate::lib::unordered_set::{
    unordered_set_21b2, unordered_set_2766, unordered_set_29da, unordered_set_2a12, unordered_set_CanonicalGroup_470c,
    unordered_set_CodeEntry_ptr_Hasher_Equals, unordered_set_Handle_HeapObject_hash_equal_to,
    unordered_set_Handle_Module_a8af, unordered_set_Handle_String__a37c, unordered_set_Handle_String__b2e5,
    unordered_set_Node_ptr, unordered_set_Node_ptr_50e2, unordered_set_Node_ptr_a740, unordered_set_OpIndex_1ff8,
    unordered_set_String16, unordered_set_Tagged_HeapObject_Hasher, unordered_set_Tagged_Object_Hasher,
    unordered_set_TraceStateObserver_ptr, unordered_set_WasmCode_ptr, unordered_set_b965, unordered_set_c981,
    unordered_set_const_BasicBlock_ptr, unordered_set_const_Zone_ptr, unordered_set_d5ea, unordered_set_i32,
    unordered_set_shared_ptr_EvaluateCallback, unordered_set_shared_ptr_WasmWrapperHandle, unordered_set_string,
    unordered_set_u32, unordered_set_usize,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::copies::lib::__iterator::erase_if_container::__libcpp_erase_if_container_b090;
use crate::src::handles::handles::Handle;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::injected_script::EvaluateCallback;
use crate::src::inspector::string_16::String16;
use crate::src::logging::log::EnumerateCompiledFunctions_Lambda_2173;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::module::Module;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::profiler::profile_generator::CodeEntry;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::wasm_engine::WasmEngine_FreeNativeModule_Lambda;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl rt::Destroy for unordered_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_i32) { unordered_set_i32::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_b965 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_b965) { unordered_set_b965::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_TraceStateObserver_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_TraceStateObserver_ptr) {
        unordered_set_TraceStateObserver_ptr::__Cr_dtor_eee2f(this)
    }
}

impl rt::Destroy for unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_CodeEntry_ptr_Hasher_Equals) {
        unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_dtor_eee2f(this)
    }
}

impl rt::Destroy for unordered_set_21b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_21b2) { unordered_set_21b2::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Node_ptr) { unordered_set_Node_ptr::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_WasmCode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_WasmCode_ptr) { unordered_set_WasmCode_ptr::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_String16) { unordered_set_String16::__Cr_dtor_b0243(this) }
}

impl unordered_set_i32 {
    #[inline]
    pub unsafe fn ctor_unordered_set_Builtin_ref(this: *mut Self, __u: *const Self) {
        __hash_table_i32_hash_i32_f592::ctor___hash_table_Builtin_9c68_ref(
            &raw mut (*this).__table_,
            &raw const (*__u).__table_,
        );
    }

    #[inline]
    pub unsafe fn op_assign_unordered_set_Builtin_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_i32_hash_i32_f592::op_assign___hash_table_Builtin_9c68_ref(
            &raw mut (*this).__table_,
            &raw mut (*__u).__table_,
        );
        this
    }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_table_i32_hash_i32_f592::end_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn emplace_Builtin_ref(
        this: *mut Self,
        __args: *mut Builtin,
    ) -> pair<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_i32_hash_i32_f592::__emplace_unique_Builtin_ref_Builtin_ref_790(
                &raw mut (*this).__table_,
                __args,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_d5794(
        this: *mut Self,
        __x: *mut i32,
    ) -> pair<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_i32_hash_i32_f592::__emplace_unique_i32_ref_790::<i32>(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_e32f5(
        this: *mut Self,
        __x: *const i32,
    ) -> pair<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_i32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_i32_hash_i32_f592::__Cr___emplace_unique_i32_ref_i32_ref_790_0b282(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_i32_ref(this: *mut Self, __k: *const i32) -> usize {
        __hash_table_i32_hash_i32_f592::__erase_unique_i32(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find_i32_ref(this: *mut Self, __k: *const i32) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_const_iterator___hash_node_i32_void_ptr_ptr::__Cr_new_T_f085d(__hash_table_i32_hash_i32_f592::find_i32(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_i32_ref_const(
        this: *const Self,
        __k: *const i32,
    ) -> __hash_const_iterator___hash_node_i32_void_ptr_ptr {
        __hash_table_i32_hash_i32_f592::find_i32_const(&raw const (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn count_i32_ref(this: *const Self, __k: *const i32) -> usize {
        __hash_table_i32_hash_i32_f592::__Cr___count_unique_i32_i32_ref_const_1999_76ee3(
            &raw const (*this).__table_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn count_Builtin_ref(this: *const Self, __k: *const Builtin) -> usize {
        __hash_table_i32_hash_i32_f592::__count_unique_Builtin(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_CodeEntry_ptr_Hasher_Equals {
    #[inline]
    pub unsafe fn ctor_unordered_set_CodeEntry_ptr_Hasher_Equals_ref(this: *mut Self, __u: *mut Self) {
        __hash_table_CodeEntry_ptr_0766::__Cr_ctor_T_df087(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }

    #[inline]
    pub unsafe fn op_assign_unordered_set_CodeEntry_ptr_Hasher_Equals_ref(
        this: *mut Self,
        __u: *mut Self,
    ) -> *mut Self {
        __hash_table_CodeEntry_ptr_0766::op_assign___hash_table_CodeEntry_ptr_0766_ref(
            &raw mut (*this).__table_,
            &raw mut (*__u).__table_,
        );
        this
    }

    #[inline]
    pub unsafe fn insert_CodeEntry_ptr_ref(
        this: *mut Self,
        __x: *const *mut CodeEntry,
    ) -> pair<__hash_const_iterator_f7d7, bool> {
        pair::<__hash_const_iterator_f7d7, bool>::__Cr_new_T_185_0b785(
            __hash_table_CodeEntry_ptr_0766::__emplace_unique_CodeEntry_ptr_ref(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn find_CodeEntry_ptr_ref(this: *mut Self, __k: *const *mut CodeEntry) -> __hash_const_iterator_f7d7 {
        __hash_const_iterator_f7d7::__Cr_new_T_f085d(__hash_table_CodeEntry_ptr_0766::find_CodeEntry_ptr(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_String16 {
    #[inline]
    pub unsafe fn __Cr_dtor_b0243(this: *mut Self) {
        __hash_table_String16_63bc::__Cr_dtor_6be62(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn insert_String16_ref(this: *mut Self, __x: *const String16) -> pair<__hash_const_iterator_602c, bool> {
        pair::<__hash_const_iterator_602c, bool>::__Cr_new_T_185_0b785(
            __hash_table_String16_63bc::__emplace_unique_String16_ref(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_ea2a9(this: *mut Self) {
        __hash_table_String16_63bc::__Cr_clear_fab58(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn find_String16_ref(this: *mut Self, __k: *const String16) -> __hash_const_iterator_602c {
        __hash_const_iterator_602c::__Cr_new_T_f085d(__hash_table_String16_63bc::find_String16(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn count_String16_ref(this: *const Self, __k: *const String16) -> usize {
        __hash_table_String16_63bc::__Cr___count_unique_String16_String16_ref_const_1999_c3d90(
            &raw const (*this).__table_,
            __k,
        )
    }
}

impl unordered_set_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn op_assign_unordered_set_TraceStateObserver_ptr_ref(this: *mut Self, __u: *const Self) -> *mut Self {
        __hash_table_4119::op_assign___hash_table_4119_ref(&raw mut (*this).__table_, &raw const (*__u).__table_);
        this
    }
}

impl unordered_set_OpIndex_1ff8 {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator<OpIndex> {
        ZoneAllocator::<OpIndex>::new_T::<__hash_node<OpIndex, OpIndex>>(
            *__hash_table_OpIndex_66dc::__node_alloc_const(&raw const (*this).__table_),
        )
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_35b2f(this: *const Self) -> __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr {
        __hash_table_OpIndex_66dc::begin_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_end_const_392e8(this: *const Self) -> __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr {
        __hash_table_OpIndex_66dc::end_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_insert_OpIndex_ref_5f0dc(
        this: *mut Self,
        __x: *const OpIndex,
    ) -> pair<__hash_const_iterator___hash_node_OpIndex_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_OpIndex_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_OpIndex_66dc::__emplace_unique_OpIndex_ref_OpIndex_ref_790(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn merge_hash_OpIndex_equal_to_OpIndex(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).op_eq(Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unordered_set:808: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __hash_table_OpIndex_66dc::__node_handle_merge_unique_5919(
            &raw mut (*this).__table_,
            &raw mut (*__source).__table_,
        );
    }

    #[inline]
    pub unsafe fn find_OpIndex_ref(
        this: *const Self,
        __k: *const OpIndex,
    ) -> __hash_const_iterator___hash_node_OpIndex_void_ptr_ptr {
        __hash_table_OpIndex_66dc::__Cr_find_OpIndex_OpIndex_ref_const_1813_327dd(&raw const (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn contains_OpIndex_ref(this: *const Self, __k: *const OpIndex) -> bool {
        __Cr_op_ne_T_T_abc4b::<OpIndex, OpIndex>(Self::find_OpIndex_ref(this, __k), Self::__Cr_end_const_392e8(this))
    }
}

impl unordered_set_Node_ptr_a740 {
    #[inline]
    pub unsafe fn __Cr_size_const_87a48(this: *const Self) -> usize {
        __hash_table_Node_ptr_5837::size_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn erase_Node_ptr_ref(this: *mut Self, __k: *const *mut Node) -> usize {
        __hash_table_Node_ptr_5837::__erase_unique_Node_ptr(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_find_Node_ptr_ref_985db(this: *mut Self, __k: *const *mut Node) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::__Cr_new_T_f085d(
            __hash_table_Node_ptr_5837::__Cr_find_Node_ptr_Node_ptr_ref_1792_e8e59(&raw mut (*this).__table_, __k),
        )
    }

    #[inline]
    pub unsafe fn count_Node_ptr_ref(this: *const Self, __k: *const *mut Node) -> usize {
        __hash_table_Node_ptr_5837::__count_unique_Node_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_b965 {
    #[inline]
    pub unsafe fn emplace_e766(
        this: *mut Self,
        __args: *mut internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        __args_2: *mut internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
    ) -> pair<__hash_const_iterator_0cb0, bool> {
        pair::<__hash_const_iterator_0cb0, bool>::__Cr_new_T_185_0b785(__hash_table_5439::__emplace_unique_4d9e(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn ctor_usize_Lambda_ref_equal_to_18ea_ref(
        this: *mut Self,
        __n: usize,
        __hf: *const EnumerateCompiledFunctions_Lambda_2173,
        __eql: *const __Cr_equal_to_7c429<pair_d290>,
    ) {
        (*this).__table_ = __hash_table_5439::new_Lambda_ref(__hf, __eql);
        __hash_table_5439::__Cr___rehash_unique_usize_d1383(&raw mut (*this).__table_, __n);
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn emplace_i32_ref(
        this: *mut Self,
        __args: *mut i32,
    ) -> pair<__hash_const_iterator___hash_node_u32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_u32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_u32_hash_u32_9f31::__Cr___emplace_unique_i32_ref_i32_ref_790_8f760(
                &raw mut (*this).__table_,
                __args,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_u32_ref(
        this: *const Self,
        __k: *const u32,
    ) -> __hash_const_iterator___hash_node_u32_void_ptr_ptr {
        __hash_table_u32_hash_u32_9f31::find_u32_const(&raw const (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const u32) -> bool {
        __Cr_op_ne_T_T_abc4b::<u32, u32>(Self::find_u32_ref(this, __k), Self::__Cr_end_const_f7e45(this))
    }
}

impl unordered_set_21b2 {
    #[inline]
    pub unsafe fn emplace_Tagged_HeapObject_ref(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
    ) -> pair<__hash_const_iterator_d0c6, bool> {
        pair::<__hash_const_iterator_d0c6, bool>::__Cr_new_T_185_0b785(
            __hash_table_0965::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_9661e(
                &raw mut (*this).__table_,
                __args,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_Tagged_HeapObject_ref_ae648(
        this: *mut Self,
        __x: *const Tagged_HeapObject,
    ) -> pair<__hash_const_iterator_d0c6, bool> {
        pair::<__hash_const_iterator_d0c6, bool>::__Cr_new_T_185_0b785(
            __hash_table_0965::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_78d21(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_Tagged_HeapObject_ref(this: *mut Self, __k: *const Tagged_HeapObject) -> usize {
        __hash_table_0965::__erase_unique_Tagged_HeapObject(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find_Tagged_HeapObject_ref(
        this: *mut Self,
        __k: *const Tagged_HeapObject,
    ) -> __hash_const_iterator_d0c6 {
        __hash_const_iterator_d0c6::__Cr_new_T_f085d(
            __hash_table_0965::__Cr_find_Tagged_HeapObject_Tagged_HeapObject_ref_1792_a9ce3(
                &raw mut (*this).__table_,
                __k,
            ),
        )
    }

    #[inline]
    pub unsafe fn count_Tagged_HeapObject_ref(this: *const Self, __k: *const Tagged_HeapObject) -> usize {
        __hash_table_0965::__Cr___count_unique_Tagged_HeapObject_Tagged_HeapObject_ref_const_1999_74c3a(
            &raw const (*this).__table_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn insert_7f04(
        this: *mut Self,
        mut __first: __hash_const_iterator_d0c6,
        __last: __hash_const_iterator_d0c6,
    ) {
        while __Cr_op_ne_T_T_abc4b::<Tagged_HeapObject, Tagged_HeapObject>(__first, __last) {
            __hash_table_0965::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_78d21(
                &raw mut (*this).__table_,
                __first.op_deref(),
            );
            __hash_const_iterator_d0c6::op_inc(&raw mut __first);
        }
    }
}

impl unordered_set_CanonicalGroup_470c {
    #[inline]
    pub unsafe fn emplace_CanonicalGroup_ref(
        this: *mut Self,
        __args: *mut TypeCanonicalizer_CanonicalGroup,
    ) -> pair<__hash_const_iterator_0783, bool> {
        pair::<__hash_const_iterator_0783, bool>::__Cr_new_T_185_0b785(
            __hash_table_CanonicalGroup_c1c1::__emplace_unique_CanonicalGroup_ref(&raw mut (*this).__table_, __args),
        )
    }

    #[inline]
    pub unsafe fn find_CanonicalGroup_ref(
        this: *const Self,
        __k: *const TypeCanonicalizer_CanonicalGroup,
    ) -> __hash_const_iterator_0783 {
        __hash_table_CanonicalGroup_c1c1::find_CanonicalGroup(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_29da {
    #[inline]
    pub unsafe fn emplace_CanonicalSingletonGroup_ref(
        this: *mut Self,
        __args: *mut TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> pair<__hash_const_iterator_fe00, bool> {
        pair::<__hash_const_iterator_fe00, bool>::__Cr_new_T_185_0b785(
            __hash_table_a359::__emplace_unique_CanonicalSingletonGroup_ref(&raw mut (*this).__table_, __args),
        )
    }

    #[inline]
    pub unsafe fn find_CanonicalSingletonGroup_ref(
        this: *const Self,
        __k: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> __hash_const_iterator_fe00 {
        __hash_table_a359::find_CanonicalSingletonGroup(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_c981 {
    #[inline]
    pub unsafe fn insert_MemoryChunk_ptr_ref(
        this: *mut Self,
        __x: *mut *const MemoryChunk,
    ) -> pair<__hash_const_iterator_3d6c, bool> {
        pair::<__hash_const_iterator_3d6c, bool>::__Cr_new_T_185_0b785(
            __hash_table_a9f8::__emplace_unique_const_MemoryChunk_ptr(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn erase_MemoryChunk_ptr_ref(this: *mut Self, __k: *const *const MemoryChunk) -> usize {
        __hash_table_a9f8::__erase_unique_const_MemoryChunk_ptr(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find_MemoryChunk_ptr_ref(
        this: *const Self,
        __k: *const *const MemoryChunk,
    ) -> __hash_const_iterator_3d6c {
        __hash_table_a9f8::find_const_MemoryChunk_ptr_const(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_2766 {
    #[inline]
    pub unsafe fn insert_Operation_ptr_ref(
        this: *mut Self,
        __x: *mut *const Operation,
    ) -> pair<__hash_const_iterator_092a, bool> {
        pair::<__hash_const_iterator_092a, bool>::__Cr_new_T_185_0b785(
            __hash_table_5b9a::__emplace_unique_const_Operation_ptr(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn count_Operation_ptr_ref(this: *const Self, __k: *const *const Operation) -> usize {
        __hash_table_5b9a::__count_unique_const_Operation_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn insert_shared_ptr_WasmWrapperHandle_ref(
        this: *mut Self,
        __x: *mut shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) -> pair_8031 {
        pair_8031::__Cr_new_T_185_0b785(__hash_table_7358::__emplace_unique_shared_ptr_WasmWrapperHandle(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_b7b15(
        this: *mut Self,
        __x: *mut usize,
    ) -> pair<__hash_const_iterator___hash_node_usize_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_usize_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_usize_hash_usize_091a::__emplace_unique_usize_ref_790::<usize>(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn find_usize_ref(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::__Cr_new_T_f085d(
            __hash_table_usize_hash_usize_091a::__Cr_find_usize_usize_ref_1792_e91b1(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_set_Handle_Module_a8af {
    #[inline]
    pub unsafe fn __Cr_insert_Handle_Module_ref_ef3af(this: *mut Self, __x: *mut Handle<Module>) -> pair_a9ec {
        pair_a9ec::__Cr_new_T_185_0b785(__hash_table_Handle_Module_e919::__emplace_unique_Handle_Module(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_Handle_Module_ref_ec1d2(this: *mut Self, __x: *const Handle<Module>) -> pair_a9ec {
        pair_a9ec::__Cr_new_T_185_0b785(__hash_table_Handle_Module_e919::__emplace_unique_Handle_Module_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Tagged_Object_Hasher {
    #[inline]
    pub unsafe fn insert_Tagged_Object_ref(
        this: *mut Self,
        __x: *mut Tagged_Object,
    ) -> pair<__hash_const_iterator_f3c8, bool> {
        pair::<__hash_const_iterator_f3c8, bool>::__Cr_new_T_185_0b785(
            __hash_table_Tagged_Object_07b9::__emplace_unique_Tagged_Object(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn find_Tagged_Object_ref(this: *mut Self, __k: *const Tagged_Object) -> __hash_const_iterator_f3c8 {
        __hash_const_iterator_f3c8::__Cr_new_T_f085d(__hash_table_Tagged_Object_07b9::find_Tagged_Object(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_d5ea {
    #[inline]
    pub unsafe fn insert_CompilationDependency_ptr_ref(
        this: *mut Self,
        __x: *const *const CompilationDependency,
    ) -> pair<__hash_const_iterator_fc21, bool> {
        pair::<__hash_const_iterator_fc21, bool>::__Cr_new_T_185_0b785(
            __hash_table_ff8a::__emplace_unique_CompilationDependency_ptr_ref(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_26f79(
        this: *mut Self,
        __x: *const string,
    ) -> pair<__hash_const_iterator___hash_node_string_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_string_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_string_e946::__Cr___emplace_unique_string_ref_string_ref_790_7bd09(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }
}

impl unordered_set_Handle_HeapObject_hash_equal_to {
    #[inline]
    pub unsafe fn insert_Handle_HeapObject_ref(this: *mut Self, __x: *const Handle<HeapObject>) -> pair_3045 {
        pair_3045::__Cr_new_T_185_0b785(__hash_table_b25b::__emplace_unique_Handle_HeapObject_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Handle_String__b2e5 {
    #[inline]
    pub unsafe fn __Cr_insert_Handle_String__ref_4f42d(this: *mut Self, __x: *const Handle<String_>) -> pair_f591 {
        pair_f591::__Cr_new_T_185_0b785(
            __hash_table_Handle_String__5826::__Cr___emplace_unique_Handle_String__ref_Handle_String__ref_790_cc76a(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_Handle_String__ref(
        this: *mut Self,
        __k: *const Handle<String_>,
    ) -> __hash_const_iterator<*mut __hash_node_Handle_String__void_ptr> {
        __hash_const_iterator::<*mut __hash_node_Handle_String__void_ptr>::__Cr_new_T_f085d(
            __hash_table_Handle_String__5826::find_Handle_String_(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_set_Handle_String__a37c {
    #[inline]
    pub unsafe fn __Cr_insert_Handle_String__ref_f70d1(this: *mut Self, __x: *const Handle<String_>) -> pair_f591 {
        pair_f591::__Cr_new_T_185_0b785(
            __hash_table_Handle_String__624d::__Cr___emplace_unique_Handle_String__ref_Handle_String__ref_790_9d2db(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn count_Handle_String__ref(this: *const Self, __k: *const Handle<String_>) -> usize {
        __hash_table_Handle_String__624d::__count_unique_Handle_String_(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Tagged_HeapObject_Hasher {
    #[inline]
    pub unsafe fn __Cr_insert_Tagged_HeapObject_ref_08253(
        this: *mut Self,
        __x: *const Tagged_HeapObject,
    ) -> pair<__hash_const_iterator_d0c6, bool> {
        pair::<__hash_const_iterator_d0c6, bool>::__Cr_new_T_185_0b785(
            __hash_table_1a95::__Cr___emplace_unique_Tagged_HeapObject_ref_Tagged_HeapObject_ref_790_4c022(
                &raw mut (*this).__table_,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_Tagged_HeapObject_ref_const(
        this: *const Self,
        __k: *const Tagged_HeapObject,
    ) -> __hash_const_iterator_d0c6 {
        __hash_table_1a95::__Cr_find_Tagged_HeapObject_Tagged_HeapObject_ref_const_1813_996d4(
            &raw const (*this).__table_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn contains_Tagged_HeapObject_ref(this: *const Self, __k: *const Tagged_HeapObject) -> bool {
        __Cr_op_ne_T_T_abc4b::<Tagged_HeapObject, Tagged_HeapObject>(
            Self::find_Tagged_HeapObject_ref_const(this, __k),
            Self::__Cr_end_const_f7e45(this),
        )
    }
}

impl unordered_set_2a12 {
    #[inline]
    pub unsafe fn insert_Tagged_SourceTextModule_ref(
        this: *mut Self,
        __x: *const internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>,
    ) -> pair_d5ad {
        pair_d5ad::__Cr_new_T_185_0b785(__hash_table_9cb6::__emplace_unique_Tagged_SourceTextModule_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_Node_ptr_50e2 {
    #[inline]
    pub unsafe fn insert_Node_ptr_ref(
        this: *mut Self,
        __x: *const *mut Node,
    ) -> pair<__hash_const_iterator_8a8b, bool> {
        pair::<__hash_const_iterator_8a8b, bool>::__Cr_new_T_185_0b785(
            __hash_table_Node_ptr_ad7a::__emplace_unique_Node_ptr_ref(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_Node_ptr_ref_789e0(this: *mut Self, __k: *const *mut Node) -> __hash_const_iterator_8a8b {
        __hash_const_iterator_8a8b::__Cr_new_T_f085d(
            __hash_table_Node_ptr_ad7a::__Cr_find_Node_ptr_Node_ptr_ref_1792_f0d55(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_set_const_Zone_ptr {
    #[inline]
    pub unsafe fn erase_Zone_ptr_ref(this: *mut Self, __k: *const *const Zone) -> usize {
        __hash_table_const_Zone_ptr_c1a8::__erase_unique_const_Zone_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn find_shared_ptr_EvaluateCallback_ref(
        this: *mut Self,
        __k: *const shared_ptr<EvaluateCallback, *mut EvaluateCallback>,
    ) -> __hash_const_iterator<*mut __hash_node_ab28> {
        __hash_const_iterator::<*mut __hash_node_ab28>::__Cr_new_T_f085d(__hash_table_9c60::__Cr_find_T_1792_5f7fd(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_set_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn contains_BasicBlock_ptr_ref(this: *const Self, __k: *const *const BasicBlock) -> bool {
        __Cr_op_ne_T_T_abc4b::<*const BasicBlock, *const BasicBlock>(
            Self::find_const(this, __k),
            Self::__Cr_end_const_f7e45(this),
        )
    }
}

#[inline]
pub unsafe fn erase_if_WasmCode_ptr_c17d(
    __c: *mut unordered_set_WasmCode_ptr,
    mut __pred: WasmEngine_FreeNativeModule_Lambda,
) -> usize {
    __libcpp_erase_if_container_b090(__c, &raw mut __pred)
}
