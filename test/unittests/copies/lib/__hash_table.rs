// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::imports::{__libcpp_verbose_abort_87ddb, __next_prime};
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr___next_hash_pow2_usize_6a6e2,
    __bucket_list_deallocator_b6cf, __hash_const_iterator___hash_node_string_void_ptr_ptr,
    __hash_iterator___hash_node_string_void_ptr_ptr, __hash_node_5ff8, __hash_node_base_5e66,
    __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_destructor_3557, __hash_node_string_void_ptr,
    __hash_table_9907, __hash_table_string_e946,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{allocator_9476, allocator_adf1};
use crate::lib::__memory::allocator_traits::{allocator_traits_7034, allocator_traits_77e5};
use crate::lib::__memory::pointer_traits::pointer_traits_69d0;
use crate::lib::__memory::unique_ptr::{unique_ptr_3daf, unique_ptr_f517, unique_ptr_ff13};
use crate::lib::__utility::pair::{pair_const_string_usize, pair_i32_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::lib::unordered_map::{__unordered_map_equal_string_e87e, __unordered_map_hasher_string_3c4e};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::base::hashing::{hash_CanonicalTypeIndex, hash_OpIndex};
use crate::src::copies::lib::__functional::operations::{equal_to_OpIndex, equal_to_const_i8_ptr};
use crate::src::copies::lib::__hash_table::{
    __bucket_list_deallocator_1612, __hash_const_iterator_2b57, __hash_iterator_8551,
    __hash_iterator___hash_node_OpIndex_void_ptr_ptr, __hash_iterator_a5d7, __hash_iterator_d41a, __hash_iterator_ece2,
    __hash_node_54bb, __hash_node_54df, __hash_node_5591, __hash_node_7495, __hash_node_7511,
    __hash_node_OpIndex_void_ptr, __hash_node_base_1586, __hash_node_base_1f8b, __hash_node_base_4bd9,
    __hash_node_base___hash_node_OpIndex_void_ptr_ptr, __hash_node_base_e959, __hash_node_base_fafc,
    __hash_node_destructor_2c17, __hash_node_destructor_82e5, __hash_node_destructor_9d67, __hash_node_destructor_b15f,
    __hash_table_1382, __hash_table_1b2b, __hash_table_1c7b, __hash_table_44bf, __hash_table_89cd, __hash_table_93fc,
    __hash_table_b6ed, __hash_table_d300, __hash_table_ee0a, __hash_table_ee5b, __hash_table_efee, __hash_table_fd44,
    __hash_table_ff8a,
};
use crate::src::copies::lib::__memory::allocator::{
    allocator_0a7c, allocator_1217, allocator_5c83, allocator_9dfe, allocator_ab4d,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_12dc, allocator_traits_2462, allocator_traits_830d, allocator_traits_d652, allocator_traits_e2ee,
    allocator_traits_fb7d,
};
use crate::src::copies::lib::__memory::construct_at::__destroy_at_a850;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_0956, unique_ptr_14b6, unique_ptr_232c, unique_ptr_250e, unique_ptr_2673, unique_ptr_3551,
    unique_ptr_3a8a, unique_ptr_408d, unique_ptr_5bd6, unique_ptr_6316, unique_ptr_6590, unique_ptr_670d,
    unique_ptr_7d0b, unique_ptr_b30e, unique_ptr_c200, unique_ptr_cc8b, unique_ptr_d90d,
};
use crate::src::copies::lib::__utility::pair::{
    pair_2a48, pair_2ed6, pair_545e, pair_const_i32_i32, pair_const_string_i32, pair_const_u32_BranchHintMap,
    pair_e0b7, pair_ea30,
};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_7cb02, __Cr_tuple_u32_ref_e6c8d};
use crate::src::copies::lib::unordered_map::{
    __unordered_map_equal_i32_7bb9, __unordered_map_equal_string_ed99, __unordered_map_hasher_i32_59a3,
    __unordered_map_hasher_string_39bf,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::Script_Type;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::torque::copies::lib::__hash_table::{
    __bucket_list_deallocator_a69a, __hash_iterator_0631, __hash_iterator_8302, __hash_node_0dda,
    __hash_node_base_5ed9, __hash_node_destructor_2beb, __hash_node_destructor_7f58, __hash_table_29a1,
};
use crate::src::torque::copies::lib::__memory::allocator::{allocator_a10f, allocator_aecf};
use crate::src::torque::copies::lib::__memory::allocator_traits::{allocator_traits_342b, allocator_traits_c916};
use crate::src::torque::copies::lib::__memory::pointer_traits::pointer_traits_d414;
use crate::src::torque::copies::lib::__memory::unique_ptr::{unique_ptr_1e5d, unique_ptr_297a, unique_ptr_6821};
use crate::src::torque::copies::lib::__utility::pair::{pair_35fc, pair_const_string_bool, pair_d049};
use crate::src::torque::copies::lib::unordered_map::{
    __unordered_map_equal_string_7c9c, __unordered_map_hasher_string_1461,
};
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::common::copies::lib::__hash_table::op_ne___hash_const_iterator___hash_node_string_void_ptr_ptr_ref;
use crate::test_::unittests::copies::lib::__algorithm::fill_n::fill_n_7552;
use crate::test_::unittests::copies::lib::__functional::hash::{
    __Cr_hash_MockJobHandle_ptr_649cb, __Cr_hash_MockJobHandle_ptr_73035, __hash_impl_InlineCacheState,
    __hash_impl_NodeType, hash_InlineCacheState, hash_NodeType, hash_const_HeapEntry_ptr, hash_const_i8_ptr,
};
use crate::test_::unittests::copies::lib::__functional::operations::{
    __Cr_equal_to_MockJobHandle_ptr_adb94, __Cr_equal_to_MockJobHandle_ptr_e8a19, equal_to_CanonicalTypeIndex,
    equal_to_InlineCacheState, equal_to_NodeType, equal_to_const_HeapEntry_ptr,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_02e1, allocator_1011, allocator_1172, allocator_29d9, allocator_3ee4, allocator_5241, allocator_5354,
    allocator_63ff, allocator_69e3, allocator_7444, allocator_887d, allocator_951f, allocator_9b15, allocator_9eac,
    allocator___hash_node_NodeType_void_ptr, allocator___hash_node_OpIndex_void_ptr, allocator_ac17, allocator_af58,
    allocator_bf54, allocator_c995, allocator_ddbe, allocator_e69c, allocator_f4dd, allocator_f83b,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    allocator_traits_0501, allocator_traits_0a76, allocator_traits_0f2d, allocator_traits_23e3, allocator_traits_395e,
    allocator_traits_4135, allocator_traits_4b7f, allocator_traits_4c15, allocator_traits_5448, allocator_traits_5c54,
    allocator_traits_5f42, allocator_traits_61b7, allocator_traits_76c9, allocator_traits_786e, allocator_traits_7c2d,
    allocator_traits_8100, allocator_traits_81fa, allocator_traits_85af, allocator_traits_9ce5, allocator_traits_ae81,
    allocator_traits_d780, allocator_traits_d845, allocator_traits_e1ac, allocator_traits_e350,
};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_14fe, __construct_at_1680, __construct_at_16f1, __construct_at_1a50, __construct_at_1e20,
    __construct_at_3107, __construct_at_50cc, __construct_at_51f5, __construct_at_58f2, __construct_at_6f46,
    __construct_at_93d7, __construct_at_9884, __construct_at_9b8e, __construct_at_a6fd, __construct_at_b049,
    __construct_at_b464, __construct_at_ba9d, __construct_at_d184, __construct_at_d18b, __construct_at_d426,
    __construct_at_e2c2, __construct_at_f5d9, __destroy_at_308c, __destroy_at_45f3, __destroy_at_ffc6,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __to_address_6a74, __to_address_a825, __to_address_bde8, __to_address_e616, pointer_traits_06df,
    pointer_traits_0fff, pointer_traits_1c58, pointer_traits_27e5, pointer_traits_4133, pointer_traits_a2b2,
    pointer_traits_a4f5, pointer_traits_abee, pointer_traits_b569, pointer_traits_de61, pointer_traits_e78b,
    pointer_traits_pair_const_Type_i32_ptr, pointer_traits_pair_const_string_CachedKey_ptr,
    pointer_traits_pair_const_u32_BranchHintMap_ptr,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1f5f_81f5f, __Cr_unique_ptr_4c80_24c80, __Cr_unique_ptr_6409_76409, __Cr_unique_ptr_8b0b_18b0b,
    __Cr_unique_ptr_9516_a9516, __Cr_unique_ptr_c280_fc280, unique_ptr_0ab3, unique_ptr_0e9e, unique_ptr_1310,
    unique_ptr_1837, unique_ptr_2838, unique_ptr_294b, unique_ptr_37f9, unique_ptr_3bde, unique_ptr_4317,
    unique_ptr_750e, unique_ptr_7e6d, unique_ptr_9e86, unique_ptr_b28d, unique_ptr_bdc0, unique_ptr_ca1f,
    unique_ptr_d789, unique_ptr_e2f1, unique_ptr_fe27,
};
use crate::test_::unittests::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_f1deb, __Cr___make_exception_guard_Lambda_Lambda_135_95efe,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0754, pair_229f, pair_4c66, pair_50ce, pair_56a3, pair_6492, pair_6851, pair_7ff3, pair_88e2, pair_b786,
    pair_const_Type_i32, pair_const_string_CachedKey, pair_const_string_unique_ptr_Entry, pair_const_usize_string,
    pair_dbf7, pair_i8_ptr_bool,
};
use crate::test_::unittests::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_0882, __try_key_extraction_4889, __try_key_extraction_6785,
    __try_key_extraction_InlineCacheState_edfb, __try_key_extraction_NodeType_Lambda_4825,
    __try_key_extraction_OpIndex_Lambda_ce29, __try_key_extraction_Type_Lambda_7fe7,
    __try_key_extraction_const_i8_ptr_86ef, __try_key_extraction_daeb, __try_key_extraction_i32_Lambda_11f3,
    __try_key_extraction_i32_Lambda_27a8, __try_key_extraction_i32_Lambda_969f,
    __try_key_extraction_i32_Lambda_Lambda_pair_i32_i32, __try_key_extraction_i32_Lambda_f80f,
    __try_key_extraction_string_Lambda_071b, __try_key_extraction_string_Lambda_0722,
    __try_key_extraction_string_Lambda_25f2, __try_key_extraction_string_Lambda_38de,
    __try_key_extraction_string_Lambda_db8c, __try_key_extraction_u32_Lambda_b117,
    __try_key_extraction_usize_Lambda_390f,
};
use crate::test_::unittests::copies::lib::tuple::tuple_Type_ref;
use crate::test_::unittests::copies::lib::unordered_map::{
    __unordered_map_equal_Type_16c6, __unordered_map_equal_string_5433, __unordered_map_equal_string_c963,
    __unordered_map_equal_usize_ad71, __unordered_map_hasher_Type_ba31, __unordered_map_hasher_string_027c,
    __unordered_map_hasher_string_869c, __unordered_map_hasher_usize_07aa,
};
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_a077 {
    pub __next_: *mut __hash_node_base_a077,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_f664 {
    pub __next_: *mut __hash_node_base_f664,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_ff68 {
    pub __next_: *mut __hash_node_base_ff68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_1b82 {
    pub __next_: *mut __hash_node_base_1b82,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_0efd {
    pub __next_: *mut __hash_node_base_0efd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_6bce {
    pub __next_: *mut __hash_node_base_6bce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_5825 {
    pub __next_: *mut __hash_node_base_5825,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_4205 {
    pub __next_: *mut __hash_node_base_4205,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_b491 {
    pub __next_: *mut __hash_node_base_b491,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_8d7a {
    pub __next_: *mut __hash_node_base_8d7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_f396 {
    pub __next_: *mut __hash_node_base_f396,
}

impl __hash_node_base_a077 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_06df::pointer_to(this) }
}

impl __hash_node_base_f664 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_27e5::pointer_to(this) }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr___ptr_d2072(this: *mut Self) -> *mut Self {
        pointer_traits_d414::__Cr_pointer_to___hash_node_base_5ed9_ref_1d5dd(this)
    }
}

impl __hash_node_base_ff68 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_b569::pointer_to(this) }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr___ptr_7338b(this: *mut Self) -> *mut Self {
        pointer_traits_69d0::__Cr_pointer_to___hash_node_base_5e66_ref_dba6c(this)
    }
}

impl __hash_node_base_1b82 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_4133::pointer_to(this) }
}

impl __hash_node_base_0efd {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_a2b2::pointer_to(this) }
}

impl __hash_node_base_6bce {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_0fff::pointer_to(this) }
}

impl __hash_node_base_5825 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_1c58::pointer_to(this) }
}

impl __hash_node_base_4205 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_de61::pointer_to(this) }
}

impl __hash_node_base_b491 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_a4f5::pointer_to(this) }
}

impl __hash_node_base_8d7a {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_abee::pointer_to(this) }
}

impl __hash_node_base_f396 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_e78b::pointer_to(this) }
}

impl __hash_node_base_a077 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_const_i8_ptr_void_ptr {
        pointer_traits_06df::pointer_to(this) as *mut __hash_node_const_i8_ptr_void_ptr
    }
}

impl __hash_node_base_f664 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_const_HeapEntry_ptr_void_ptr {
        pointer_traits_27e5::pointer_to(this) as *mut __hash_node_const_HeapEntry_ptr_void_ptr
    }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr___upcast_bbb8a(this: *mut Self) -> *mut __hash_node_0dda {
        pointer_traits_d414::__Cr_pointer_to___hash_node_base_5ed9_ref_1d5dd(this) as *mut __hash_node_0dda
    }
}

impl __hash_node_base_ff68 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_e83b {
        pointer_traits_b569::pointer_to(this) as *mut __hash_node_e83b
    }
}

impl __hash_node_base_1b82 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_55b8 {
        pointer_traits_4133::pointer_to(this) as *mut __hash_node_55b8
    }
}

impl __hash_node_base_0efd {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_3016 {
        pointer_traits_a2b2::pointer_to(this) as *mut __hash_node_3016
    }
}

impl __hash_node_base_6bce {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_85c7 {
        pointer_traits_0fff::pointer_to(this) as *mut __hash_node_85c7
    }
}

impl __hash_node_base_5825 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_InlineCacheState_void_ptr {
        pointer_traits_1c58::pointer_to(this) as *mut __hash_node_InlineCacheState_void_ptr
    }
}

impl __hash_node_base_4205 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_NodeType_void_ptr {
        pointer_traits_de61::pointer_to(this) as *mut __hash_node_NodeType_void_ptr
    }
}

impl __hash_node_base_b491 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
        pointer_traits_a4f5::pointer_to(this) as *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294
    }
}

impl __hash_node_base_8d7a {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
        pointer_traits_abee::pointer_to(this) as *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d
    }
}

impl __hash_node_base_f396 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_CanonicalTypeIndex_void_ptr {
        pointer_traits_e78b::pointer_to(this) as *mut __hash_node_CanonicalTypeIndex_void_ptr
    }
}

impl __hash_node_base_a077 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_const_i8_ptr_void_ptr)).__hash_ }
}

impl __hash_node_base_f664 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_const_HeapEntry_ptr_void_ptr)).__hash_
    }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr___hash_const_80503(this: *const Self) -> usize { (*(this as *const __hash_node_0dda)).__hash_ }
}

impl __hash_node_base_ff68 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_e83b)).__hash_ }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr___hash_const_f8c00(this: *const Self) -> usize { (*(this as *const __hash_node_5ff8)).__hash_ }
}

impl __hash_node_base_1b82 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_55b8)).__hash_ }
}

impl __hash_node_base_0efd {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_3016)).__hash_ }
}

impl __hash_node_base_6bce {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_85c7)).__hash_ }
}

impl __hash_node_base_5825 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_InlineCacheState_void_ptr)).__hash_
    }
}

impl __hash_node_base_4205 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_NodeType_void_ptr)).__hash_ }
}

impl __hash_node_base_b491 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294)).__hash_
    }
}

impl __hash_node_base_8d7a {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d)).__hash_
    }
}

impl __hash_node_base_f396 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_CanonicalTypeIndex_void_ptr)).__hash_
    }
}

impl __hash_node_base_a077 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_f664 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr_new_b0384() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_ff68 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_1b82 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_0efd {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_6bce {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_5825 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_4205 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_b491 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_8d7a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_f396 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_a077 {
    #[inline]
    pub unsafe fn new___hash_node_base_a077_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_f664 {
    #[inline]
    pub unsafe fn new___hash_node_base_f664_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5ed9_ptr_f9dd5(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_ff68 {
    #[inline]
    pub unsafe fn new___hash_node_base_ff68_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5e66_ptr_2b96b(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_1b82 {
    #[inline]
    pub unsafe fn new___hash_node_base_1b82_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_0efd {
    #[inline]
    pub unsafe fn new___hash_node_base_0efd_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_6bce {
    #[inline]
    pub unsafe fn new___hash_node_base_6bce_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_5825 {
    #[inline]
    pub unsafe fn new___hash_node_base_5825_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_4205 {
    #[inline]
    pub unsafe fn new___hash_node_base_4205_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_b491 {
    #[inline]
    pub unsafe fn new___hash_node_base_b491_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_8d7a {
    #[inline]
    pub unsafe fn new___hash_node_base_8d7a_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_f396 {
    #[inline]
    pub unsafe fn new___hash_node_base_f396_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_const_i8_ptr_void_ptr {
    pub base: __hash_node_base_a077,
    pub __hash_: usize,
    pub __value_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_const_HeapEntry_ptr_void_ptr {
    pub base: __hash_node_base_f664,
    pub __hash_: usize,
    pub __value_: *const HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_e83b {
    pub base: __hash_node_base_ff68,
    pub __hash_: usize,
    pub __value_: pair_const_string_unique_ptr_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_55b8 {
    pub base: __hash_node_base_1b82,
    pub __hash_: usize,
    pub __value_: pair_const_string_CachedKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_3016 {
    pub base: __hash_node_base_0efd,
    pub __hash_: usize,
    pub __value_: pair_const_usize_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_85c7 {
    pub base: __hash_node_base_6bce,
    pub __hash_: usize,
    pub __value_: pair_const_Type_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_InlineCacheState_void_ptr {
    pub base: __hash_node_base_5825,
    pub __hash_: usize,
    pub __value_: InlineCacheState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_NodeType_void_ptr {
    pub base: __hash_node_base_4205,
    pub __hash_: usize,
    pub __value_: NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
    pub base: __hash_node_base_b491,
    pub __hash_: usize,
    pub __value_: *mut MockPlatform_MockJobHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
    pub base: __hash_node_base_8d7a,
    pub __hash_: usize,
    pub __value_: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_CanonicalTypeIndex_void_ptr {
    pub base: __hash_node_base_f396,
    pub __hash_: usize,
    pub __value_: CanonicalTypeIndex,
}

impl __hash_node_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const i8 { &raw mut (*this).__value_ }
}

impl __hash_node_const_HeapEntry_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const HeapEntry { &raw mut (*this).__value_ }
}

impl __hash_node_0dda {
    #[inline]
    pub unsafe fn __Cr___get_value_68337(this: *mut Self) -> *mut pair_const_string_bool { &raw mut (*this).__value_ }
}

impl __hash_node_e83b {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_unique_ptr_Entry { &raw mut (*this).__value_ }
}

impl __hash_node_55b8 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_CachedKey { &raw mut (*this).__value_ }
}

impl __hash_node_3016 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_usize_string { &raw mut (*this).__value_ }
}

impl __hash_node_85c7 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_Type_i32 { &raw mut (*this).__value_ }
}

impl __hash_node_InlineCacheState_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut InlineCacheState { &raw mut (*this).__value_ }
}

impl __hash_node_NodeType_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut NodeType { &raw mut (*this).__value_ }
}

impl __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut MockPlatform_MockJobHandle { &raw mut (*this).__value_ }
}

impl __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
    #[inline]
    pub unsafe fn __get_value(
        this: *mut Self,
    ) -> *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle {
        &raw mut (*this).__value_
    }
}

impl __hash_node_CanonicalTypeIndex_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut CanonicalTypeIndex { &raw mut (*this).__value_ }
}

impl __hash_node_const_i8_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_5886(this: *mut Self, __hash: usize, __na: allocator_3ee4, __args: *const i8) {
        *(this as *mut __hash_node_base_a077) =
            __hash_node_base_a077::new___hash_node_base_a077_ptr(std::ptr::null_mut::<__hash_node_base_a077>());
        (*this).__hash_ = __hash;
        allocator_traits_76c9::construct_const_i8_ptr_const_i8_ptr_0(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_const_HeapEntry_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_8a7f(this: *mut Self, __hash: usize, __na: allocator_c995, __args: *const HeapEntry) {
        *(this as *mut __hash_node_base_f664) =
            __hash_node_base_f664::new___hash_node_base_f664_ptr(std::ptr::null_mut::<__hash_node_base_f664>());
        (*this).__hash_ = __hash;
        allocator_traits_5448::construct_776f(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_54df {
    #[inline]
    pub unsafe fn ctor_ab88(this: *mut Self, __hash: usize, __na: allocator_9dfe, __args: pair_const_i32_i32) {
        *(this as *mut __hash_node_base_1f8b) =
            __hash_node_base_1f8b::new___hash_node_base_1f8b_ptr(std::ptr::null_mut::<__hash_node_base_1f8b>());
        (*this).__hash_ = __hash;
        allocator_traits_12dc::construct_b894(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_a9fc(this: *mut Self, __hash: usize, __na: allocator_9dfe, __args: pair_i32_i32) {
        *(this as *mut __hash_node_base_1f8b) =
            __hash_node_base_1f8b::new___hash_node_base_1f8b_ptr(std::ptr::null_mut::<__hash_node_base_1f8b>());
        (*this).__hash_ = __hash;
        allocator_traits_12dc::construct_49dd(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_7095(this: *mut Self, __hash: usize, __na: allocator_9dfe, __args: pair_const_i32_i32) {
        *(this as *mut __hash_node_base_1f8b) =
            __hash_node_base_1f8b::new___hash_node_base_1f8b_ptr(std::ptr::null_mut::<__hash_node_base_1f8b>());
        (*this).__hash_ = __hash;
        allocator_traits_12dc::construct_d601(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_c2ed(this: *mut Self, __hash: usize, __na: allocator_9dfe, __args: pair_const_i32_i32) {
        *(this as *mut __hash_node_base_1f8b) =
            __hash_node_base_1f8b::new___hash_node_base_1f8b_ptr(std::ptr::null_mut::<__hash_node_base_1f8b>());
        (*this).__hash_ = __hash;
        allocator_traits_12dc::construct_4b66(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_b257(this: *mut Self, __hash: usize, __na: allocator_9dfe, __args: pair_i32_i32) {
        *(this as *mut __hash_node_base_1f8b) =
            __hash_node_base_1f8b::new___hash_node_base_1f8b_ptr(std::ptr::null_mut::<__hash_node_base_1f8b>());
        (*this).__hash_ = __hash;
        allocator_traits_12dc::construct_e6d1(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_5591 {
    #[inline]
    pub unsafe fn ctor_d317(
        this: *mut Self,
        __hash: usize,
        __na: allocator_ab4d,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_7cb02,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_e959) =
            __hash_node_base_e959::new___hash_node_base_e959_ptr(std::ptr::null_mut::<__hash_node_base_e959>());
        (*this).__hash_ = __hash;
        allocator_traits_e2ee::construct_4302(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_0dda {
    #[inline]
    pub unsafe fn ctor_017e(this: *mut Self, __hash: usize, __na: allocator_a10f, __args: *mut pair_i8_ptr_bool) {
        *(this as *mut __hash_node_base_5ed9) = __hash_node_base_5ed9::__Cr_new___hash_node_base_5ed9_ptr_f9dd5(
            std::ptr::null_mut::<__hash_node_base_5ed9>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_342b::construct_fde3(__na, Self::__Cr___get_value_68337(this), __args);
    }
}

impl __hash_node_7495 {
    #[inline]
    pub unsafe fn ctor_5fc8(this: *mut Self, __hash: usize, __na: allocator_5c83, __args: *mut pair_const_string_i32) {
        *(this as *mut __hash_node_base_fafc) =
            __hash_node_base_fafc::new___hash_node_base_fafc_ptr(std::ptr::null_mut::<__hash_node_base_fafc>());
        (*this).__hash_ = __hash;
        allocator_traits_2462::construct_d30b(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_e83b {
    #[inline]
    pub unsafe fn ctor_4619(
        this: *mut Self,
        __hash: usize,
        __na: allocator_5354,
        __args: *const i8,
        __args_4: *mut *mut rt::c_void,
    ) {
        *(this as *mut __hash_node_base_ff68) =
            __hash_node_base_ff68::new___hash_node_base_ff68_ptr(std::ptr::null_mut::<__hash_node_base_ff68>());
        (*this).__hash_ = __hash;
        allocator_traits_e350::construct_39b6(__na, Self::__get_value(this), __args, __args_4);
    }
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn ctor_86b6(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9476,
        __args: *mut string,
        __args_4: *mut usize,
    ) {
        *(this as *mut __hash_node_base_5e66) = __hash_node_base_5e66::__Cr_new___hash_node_base_5e66_ptr_2b96b(
            std::ptr::null_mut::<__hash_node_base_5e66>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_77e5::construct_0c90(__na, Self::__Cr___get_value_901be(this), __args, __args_4);
    }
}

impl __hash_node_55b8 {
    #[inline]
    pub unsafe fn ctor_f960(
        this: *mut Self,
        __hash: usize,
        __na: allocator_1011,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_1b82) =
            __hash_node_base_1b82::new___hash_node_base_1b82_ptr(std::ptr::null_mut::<__hash_node_base_1b82>());
        (*this).__hash_ = __hash;
        allocator_traits_0f2d::construct_6408(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_54bb {
    #[inline]
    pub unsafe fn ctor_f0ee(
        this: *mut Self,
        __hash: usize,
        __na: allocator_1217,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_e6c8d,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_1586) =
            __hash_node_base_1586::new___hash_node_base_1586_ptr(std::ptr::null_mut::<__hash_node_base_1586>());
        (*this).__hash_ = __hash;
        allocator_traits_fb7d::construct_b990(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_3016 {
    #[inline]
    pub unsafe fn ctor_f2c6(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9b15,
        __args: *mut pair_const_usize_string,
    ) {
        *(this as *mut __hash_node_base_0efd) =
            __hash_node_base_0efd::new___hash_node_base_0efd_ptr(std::ptr::null_mut::<__hash_node_base_0efd>());
        (*this).__hash_ = __hash;
        allocator_traits_5f42::construct_fc50(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_85c7 {
    #[inline]
    pub unsafe fn ctor_95f0(
        this: *mut Self,
        __hash: usize,
        __na: allocator_ac17,
        __args: piecewise_construct_t,
        __args_4: tuple_Type_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_6bce) =
            __hash_node_base_6bce::new___hash_node_base_6bce_ptr(std::ptr::null_mut::<__hash_node_base_6bce>());
        (*this).__hash_ = __hash;
        allocator_traits_4135::construct_e919(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_InlineCacheState_void_ptr {
    #[inline]
    pub unsafe fn ctor_5ea5(this: *mut Self, __hash: usize, __na: allocator_5241, __args: InlineCacheState) {
        *(this as *mut __hash_node_base_5825) =
            __hash_node_base_5825::new___hash_node_base_5825_ptr(std::ptr::null_mut::<__hash_node_base_5825>());
        (*this).__hash_ = __hash;
        allocator_traits_395e::construct_InlineCacheState_172f(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn ctor_c760(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_OpIndex_void_ptr,
        __args: OpIndex,
    ) {
        *(this as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr) = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::new___hash_node_base___hash_node_OpIndex_void_ptr_ptr_ptr(std::ptr::null_mut::<__hash_node_base___hash_node_OpIndex_void_ptr_ptr>());
        (*this).__hash_ = __hash;
        allocator_traits_9ce5::construct_OpIndex_OpIndex_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_NodeType_void_ptr {
    #[inline]
    pub unsafe fn ctor_0784(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_NodeType_void_ptr,
        __args: NodeType,
    ) {
        *(this as *mut __hash_node_base_4205) =
            __hash_node_base_4205::new___hash_node_base_4205_ptr(std::ptr::null_mut::<__hash_node_base_4205>());
        (*this).__hash_ = __hash;
        allocator_traits_81fa::construct_NodeType_NodeType_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
    #[inline]
    pub unsafe fn ctor_5d22(
        this: *mut Self,
        __hash: usize,
        __na: allocator_e69c,
        __args: *mut MockPlatform_MockJobHandle,
    ) {
        *(this as *mut __hash_node_base_b491) =
            __hash_node_base_b491::new___hash_node_base_b491_ptr(std::ptr::null_mut::<__hash_node_base_b491>());
        (*this).__hash_ = __hash;
        allocator_traits_8100::construct_e1d6(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
    #[inline]
    pub unsafe fn ctor_148d(
        this: *mut Self,
        __hash: usize,
        __na: allocator_bf54,
        __args: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) {
        *(this as *mut __hash_node_base_8d7a) =
            __hash_node_base_8d7a::new___hash_node_base_8d7a_ptr(std::ptr::null_mut::<__hash_node_base_8d7a>());
        (*this).__hash_ = __hash;
        allocator_traits_61b7::construct_a306(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_CanonicalTypeIndex_void_ptr {
    #[inline]
    pub unsafe fn ctor_7245(this: *mut Self, __hash: usize, __na: allocator_29d9, __args: CanonicalTypeIndex) {
        *(this as *mut __hash_node_base_f396) =
            __hash_node_base_f396::new___hash_node_base_f396_ptr(std::ptr::null_mut::<__hash_node_base_f396>());
        (*this).__hash_ = __hash;
        allocator_traits_85af::construct_5833(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_e83b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_55b8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_3016 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_41bc {
    pub __node_: *mut __hash_node_base_a077,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_83a0 {
    pub __node_: *mut __hash_node_base_f664,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_17f6 {
    pub __node_: *mut __hash_node_base_ff68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_fa54 {
    pub __node_: *mut __hash_node_base_1b82,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_677f {
    pub __node_: *mut __hash_node_base_0efd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_25b4 {
    pub __node_: *mut __hash_node_base_6bce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_18ce {
    pub __node_: *mut __hash_node_base_5825,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_4dd6 {
    pub __node_: *mut __hash_node_base_4205,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_9625 {
    pub __node_: *mut __hash_node_base_b491,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_2bb7 {
    pub __node_: *mut __hash_node_base_8d7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_c526 {
    pub __node_: *mut __hash_node_base_f396,
}

impl __hash_iterator_a5d7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node_: std::ptr::null_mut::<__hash_node_base_1f8b>() } }
}

impl __hash_iterator_d41a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node_: std::ptr::null_mut::<__hash_node_base_fafc>() } }
}

impl __hash_iterator_a5d7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_i32 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(self.__node_))
    }
}

impl __hash_iterator_17f6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_unique_ptr_Entry {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_e83b::__get_value(__hash_node_base_ff68::__upcast(self.__node_))
    }
}

impl __hash_iterator_0631 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_aad1e(self) -> *mut pair_const_string_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_5ff8::__Cr___get_value_901be(__hash_node_base_5e66::__Cr___upcast_e5722(self.__node_))
    }
}

impl __hash_iterator_fa54 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_CachedKey {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_55b8::__get_value(__hash_node_base_1b82::__upcast(self.__node_))
    }
}

impl __hash_iterator_677f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_usize_string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_3016::__get_value(__hash_node_base_0efd::__upcast(self.__node_))
    }
}

impl __hash_iterator_fa54 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_CachedKey {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_string_CachedKey_ptr::pointer_to(__hash_node_55b8::__get_value(
            __hash_node_base_1b82::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_8551 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_BranchHintMap {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_u32_BranchHintMap_ptr::pointer_to(__hash_node_54bb::__get_value(
            __hash_node_base_1586::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_25b4 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Type_i32 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_Type_i32_ptr::pointer_to(__hash_node_85c7::__get_value(
            __hash_node_base_6bce::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_d41a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_17f6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_677f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_9625 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_2bb7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_iterator_9625_ref(__x: __hash_iterator_9625, __y: __hash_iterator_9625) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_0631, __y: __hash_iterator_0631) -> bool { __x.__node_ == __y.__node_ }

#[inline]
pub unsafe fn op_eq___hash_iterator_fa54_ref(__x: __hash_iterator_fa54, __y: __hash_iterator_fa54) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_17f6_ref(__x: __hash_iterator_17f6, __y: __hash_iterator_17f6) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_677f_ref(__x: __hash_iterator_677f, __y: __hash_iterator_677f) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_2bb7_ref(__x: __hash_iterator_2bb7, __y: __hash_iterator_2bb7) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator___hash_node_string_void_ptr_ptr_ref(
    __x: __hash_iterator___hash_node_string_void_ptr_ptr,
    __y: __hash_iterator___hash_node_string_void_ptr_ptr,
) -> bool {
    __x.__node_ == __y.__node_
}

impl __hash_iterator_41bc {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_a077) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_83a0 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_f664) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_8302 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5ed9_ptr_d954e(__node: *mut __hash_node_base_5ed9) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_17f6 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_ff68) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0631 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5e66_ptr_7761c(__node: *mut __hash_node_base_5e66) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_fa54 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_1b82) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_677f {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_0efd) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_25b4 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_6bce) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_18ce {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_5825) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_4dd6 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_4205) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_9625 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_b491) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_2bb7 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_8d7a) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_c526 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_f396) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_5ee0 {
    pub __node_: *mut __hash_node_base_a077,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_6a76 {
    pub __node_: *mut __hash_node_base_f664,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_539c {
    pub __node_: *mut __hash_node_base_fafc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_84fe {
    pub __node_: *mut __hash_node_base_ff68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_a657 {
    pub __node_: *mut __hash_node_base_5825,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_6dce {
    pub __node_: *mut __hash_node_base_4205,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_348c {
    pub __node_: *mut __hash_node_base_b491,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_1e82 {
    pub __node_: *mut __hash_node_base_8d7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_74fe {
    pub __node_: *mut __hash_node_base_f396,
}

impl __hash_const_iterator_2b57 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node_: std::ptr::null_mut::<__hash_node_base_1f8b>() } }
}

impl __hash_const_iterator_539c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node_: std::ptr::null_mut::<__hash_node_base_fafc>() } }
}

impl __hash_const_iterator_5ee0 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_41bc) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_6a76 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_83a0) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_539c {
    #[inline]
    pub unsafe fn new___hash_iterator_d41a_ref(__x: __hash_iterator_d41a) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_a657 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_18ce) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_6dce {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_4dd6) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_348c {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_9625) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_1e82 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_2bb7) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_74fe {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_c526) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_84fe {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_string_unique_ptr_Entry {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_e83b::__get_value(__hash_node_base_ff68::__upcast(self.__node_))
    }
}

impl __hash_const_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_string_void_ptr::__Cr___get_value_06011(
            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_0c189(self.__node_),
        )
    }
}

impl __hash_const_iterator_6dce {
    #[inline]
    pub unsafe fn op_deref(self) -> *const NodeType {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_NodeType_void_ptr::__get_value(__hash_node_base_4205::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_1e82 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *const *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d::__get_value(__hash_node_base_8d7a::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_348c {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut MockPlatform_MockJobHandle {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294::__get_value(__hash_node_base_b491::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_2b57 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_const_iterator_84fe {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_const_iterator_6dce {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_const_iterator_348c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_const_iterator_1e82 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_5ee0_ref(
    __x: __hash_const_iterator_5ee0,
    __y: __hash_const_iterator_5ee0,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_a657_ref(
    __x: __hash_const_iterator_a657,
    __y: __hash_const_iterator_a657,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_6dce_ref(
    __x: __hash_const_iterator_6dce,
    __y: __hash_const_iterator_6dce,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_539c_ref(
    __x: __hash_const_iterator_539c,
    __y: __hash_const_iterator_539c,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_348c_ref(
    __x: __hash_const_iterator_348c,
    __y: __hash_const_iterator_348c,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_1e82_ref(
    __x: __hash_const_iterator_1e82,
    __y: __hash_const_iterator_1e82,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_84fe_ref(
    __x: __hash_const_iterator_84fe,
    __y: __hash_const_iterator_84fe,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_6a76_ref(
    __x: __hash_const_iterator_6a76,
    __y: __hash_const_iterator_6a76,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_5ee0_ref(
    __x: __hash_const_iterator_5ee0,
    __y: __hash_const_iterator_5ee0,
) -> bool {
    !op_eq___hash_const_iterator_5ee0_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_a657_ref(
    __x: __hash_const_iterator_a657,
    __y: __hash_const_iterator_a657,
) -> bool {
    !op_eq___hash_const_iterator_a657_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_6dce_ref(
    __x: __hash_const_iterator_6dce,
    __y: __hash_const_iterator_6dce,
) -> bool {
    !op_eq___hash_const_iterator_6dce_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_539c_ref(
    __x: __hash_const_iterator_539c,
    __y: __hash_const_iterator_539c,
) -> bool {
    !op_eq___hash_const_iterator_539c_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_348c_ref(
    __x: __hash_const_iterator_348c,
    __y: __hash_const_iterator_348c,
) -> bool {
    !op_eq___hash_const_iterator_348c_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __hash_const_iterator_1e82, __y: __hash_const_iterator_1e82) -> bool {
    !op_eq___hash_const_iterator_1e82_ref(__x, __y)
}

impl __hash_const_iterator_5ee0 {
    #[inline]
    pub unsafe fn new___hash_node_base_a077_ptr(__node: *mut __hash_node_base_a077) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_539c {
    #[inline]
    pub unsafe fn new___hash_node_base_fafc_ptr(__node: *mut __hash_node_base_fafc) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_84fe {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_ff68) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_a657 {
    #[inline]
    pub unsafe fn new___hash_node_base_5825_ptr(__node: *mut __hash_node_base_5825) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_6710 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_1228 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_b97f {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_e942 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_9073 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_dc50 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_20a0 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_e46d {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_830e {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_816f {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_9dc0 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_6a78 {
    pub __size_: usize,
}

impl __bucket_list_deallocator_6710 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_1228 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_new_9e0a5() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b97f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_e942 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_9073 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_dc50 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_20a0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_e46d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_830e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_816f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_9dc0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_6a78 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_6710 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_1228 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_size_a19d2(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_b97f {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_e942 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_9073 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_dc50 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_20a0 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_e46d {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_830e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_816f {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_9dc0 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_6a78 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_6710 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_1228 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_size_const_fea8c(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_b97f {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_size_const_ae35f(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_e942 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_9073 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_dc50 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_20a0 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_e46d {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_830e {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_816f {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_9dc0 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_6a78 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_6710 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_af58 { this as *mut allocator_af58 }
}

impl __bucket_list_deallocator_1228 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_887d { this as *mut allocator_887d }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr___alloc_5f263(this: *mut Self) -> *mut allocator_aecf { this as *mut allocator_aecf }
}

impl __bucket_list_deallocator_b97f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_7444 { this as *mut allocator_7444 }
}

impl __bucket_list_deallocator_e942 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_f83b { this as *mut allocator_f83b }
}

impl __bucket_list_deallocator_9073 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_1172 { this as *mut allocator_1172 }
}

impl __bucket_list_deallocator_dc50 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_9eac { this as *mut allocator_9eac }
}

impl __bucket_list_deallocator_20a0 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ddbe { this as *mut allocator_ddbe }
}

impl __bucket_list_deallocator_e46d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_69e3 { this as *mut allocator_69e3 }
}

impl __bucket_list_deallocator_830e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_f4dd { this as *mut allocator_f4dd }
}

impl __bucket_list_deallocator_816f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_63ff { this as *mut allocator_63ff }
}

impl __bucket_list_deallocator_9dc0 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_951f { this as *mut allocator_951f }
}

impl __bucket_list_deallocator_6a78 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_02e1 { this as *mut allocator_02e1 }
}

impl __bucket_list_deallocator_6710 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_a077) {
        allocator_traits_786e::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_1228 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_f664) {
        allocator_traits_0a76::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_5ed9_ptr_ptr_11289(this: *mut Self, __p: *mut *mut __hash_node_base_5ed9) {
        allocator_traits_c916::__Cr_deallocate_allocator_aecf_ref___hash_node_base_5ed9_ptr_pt_c61b3(
            Self::__Cr___alloc_5f263(this),
            __p,
            *Self::__Cr_size_a19d2(this),
        );
    }
}

impl __bucket_list_deallocator_b97f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_ff68) {
        allocator_traits_4c15::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_e942 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_1b82) {
        allocator_traits_23e3::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_9073 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_0efd) {
        allocator_traits_d780::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_dc50 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_6bce) {
        allocator_traits_d845::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_20a0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_5825) {
        allocator_traits_e1ac::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_e46d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr) {
        allocator_traits_5c54::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_830e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_4205) {
        allocator_traits_4b7f::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_816f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_8d7a) {
        allocator_traits_0501::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_9dc0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_b491) {
        allocator_traits_7c2d::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_6a78 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_f396) {
        allocator_traits_ae81::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_cd6e {
    pub __na_: *mut allocator_3ee4,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_4144 {
    pub __na_: *mut allocator_c995,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_1c68 {
    pub __na_: *mut allocator_5354,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_f69e {
    pub __na_: *mut allocator_1011,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_329b {
    pub __na_: *mut allocator_9b15,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_812a {
    pub __na_: *mut allocator_ac17,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_f996 {
    pub __na_: *mut allocator_5241,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_235d {
    pub __na_: *mut allocator___hash_node_OpIndex_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_7fbc {
    pub __na_: *mut allocator___hash_node_NodeType_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_a33e {
    pub __na_: *mut allocator_bf54,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_18d9 {
    pub __na_: *mut allocator_e69c,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_8f46 {
    pub __na_: *mut allocator_29d9,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_cd6e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3ee4, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_4144 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c995, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_7f58 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_a10f_ref_bool_db5f0(__na: *mut allocator_a10f, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_1c68 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5354, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_2beb {
    #[inline]
    pub unsafe fn __Cr_new_allocator_9476_ref_bool_8803e(__na: *mut allocator_9476, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_f69e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_1011, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_329b {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9b15, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_812a {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ac17, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_f996 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5241, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_235d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___hash_node_OpIndex_void_ptr, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_7fbc {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___hash_node_NodeType_void_ptr, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_a33e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_bf54, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_18d9 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e69c, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_8f46 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_29d9, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_cd6e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_const_i8_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_76c9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_4144 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_const_HeapEntry_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_5448::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_1c68 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_e83b) {
        if (*this).__value_constructed {
            allocator_traits_e350::destroy_3fda(*(*this).__na_, __hash_node_e83b::__get_value(__p));
            __destroy_at_ffc6(__p);
        }
        if !__p.is_null() {
            allocator_traits_e350::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_f69e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_55b8) {
        if (*this).__value_constructed {
            allocator_traits_0f2d::destroy_pair_const_string_CachedKey_0(
                *(*this).__na_,
                __hash_node_55b8::__get_value(__p),
            );
            __destroy_at_45f3(__p);
        }
        if !__p.is_null() {
            allocator_traits_0f2d::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_329b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_3016) {
        if (*this).__value_constructed {
            allocator_traits_5f42::destroy_pair_const_usize_string_0(
                *(*this).__na_,
                __hash_node_3016::__get_value(__p),
            );
            __destroy_at_308c(__p);
        }
        if !__p.is_null() {
            allocator_traits_5f42::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_812a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_85c7) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4135::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_f996 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_InlineCacheState_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_395e::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_235d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_OpIndex_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_9ce5::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_7fbc {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_NodeType_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_81fa::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_a33e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_61b7::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_18d9 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_8100::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_8f46 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_CanonicalTypeIndex_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_85af::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_const_i8_ptr_b7fa {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_2838,
    pub __first_node_: __hash_node_base_a077,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_92d1 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_ca1f,
    pub __first_node_: __hash_node_base_f664,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_92c2 {
    // --- Member data begin ---
    pub __bucket_list_: __Cr_unique_ptr_9516_a9516,
    pub __first_node_: __hash_node_base_ff68,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_b095 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_294b,
    pub __first_node_: __hash_node_base_1b82,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4677 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_1310,
    pub __first_node_: __hash_node_base_0efd,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_02c7 {
    // --- Member data begin ---
    pub __bucket_list_: __Cr_unique_ptr_c280_fc280,
    pub __first_node_: __hash_node_base_6bce,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_InlineCacheState_18e2 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_0ab3,
    pub __first_node_: __hash_node_base_5825,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_OpIndex_a08c {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_e2f1,
    pub __first_node_: __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_NodeType_c645 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_37f9,
    pub __first_node_: __hash_node_base_4205,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ccf1 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_1837,
    pub __first_node_: __hash_node_base_8d7a,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1a75 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_fe27,
    pub __first_node_: __hash_node_base_b491,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1023 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_0e9e,
    pub __first_node_: __hash_node_base_f396,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_size_d8a62(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_size_51a7e(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_89cd {
    #[inline]
    pub unsafe fn __copy_construct___hash_node_base_1f8b_ptr(
        this: *mut Self,
        mut __other_iter: *mut __hash_node_base_1f8b,
        mut __own_iter: *mut __hash_node_base_1f8b,
        mut __current_chash: usize,
    ) {
        let bucket_count = Self::bucket_count(this);
        while !__other_iter.is_null() {
            {
                let mut new_node =
                    Self::__Cr___construct_node_hash_pair_const_i32_i32_ref_usize_pair_const_i32_i32_ref_1855_ee4e4(
                        this,
                        __hash_node_base_1f8b::__hash(__other_iter),
                        __hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(__other_iter)),
                    );
                let ___new_node = rt::guard(&raw mut new_node);
                let new_chash = __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base_1f8b::__hash(
                        unique_ptr_b30e::op_arrow(&raw const new_node) as *const __hash_node_base_1f8b
                    ),
                    bucket_count,
                );
                if new_chash != __current_chash {
                    *unique_ptr_5bd6::op_index(&raw const (*this).__bucket_list_, new_chash) = __own_iter;
                    __current_chash = new_chash;
                }
                (*__own_iter).__next_ = unique_ptr_b30e::release(&raw mut new_node) as *mut __hash_node_base_1f8b;
                __own_iter = (*__own_iter).__next_;
            }
            __other_iter = (*__other_iter).__next_;
        }
    }

    #[inline]
    pub unsafe fn __copy_construct(this: *mut Self, mut __other_iter: *mut __hash_node_base_1f8b) {
        let mut own_iter = __hash_node_base_1f8b::__ptr(&raw mut (*this).__first_node_);
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f1deb);
        __Cr___make_exception_guard_Lambda_Lambda_135_95efe(
            &raw mut guard,
            __hash_table_89cd___copy_construct_Lambda { this_: this },
        );
        {
            let mut new_node =
                Self::__Cr___construct_node_hash_pair_const_i32_i32_ref_usize_pair_const_i32_i32_ref_1855_ee4e4(
                    this,
                    __hash_node_base_1f8b::__hash(__other_iter),
                    __hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(__other_iter)),
                );
            let ___new_node = rt::guard(&raw mut new_node);
            (*own_iter).__next_ = unique_ptr_b30e::release(&raw mut new_node) as *mut __hash_node_base_1f8b;
        }
        let current_chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base_1f8b::__hash((*own_iter).__next_),
            Self::bucket_count(this),
        );
        *unique_ptr_5bd6::op_index(&raw const (*this).__bucket_list_, current_chash) = own_iter;
        __other_iter = (*__other_iter).__next_;
        own_iter = (*own_iter).__next_;
        Self::__copy_construct___hash_node_base_1f8b_ptr(this, __other_iter, own_iter, current_chash);
        __Cr___exception_guard_noexceptions_Lambda_f1deb::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___copy_construct_Lambda {
    pub this_: *mut __hash_table_89cd,
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_const_i8_ptr { this as *mut hash_const_i8_ptr }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_const_HeapEntry_ptr {
        this as *mut hash_const_HeapEntry_ptr
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_hash_function_31900(this: *mut Self) -> *mut __unordered_map_hasher_string_1461 {
        this as *mut __unordered_map_hasher_string_1461
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_869c {
        this as *mut __unordered_map_hasher_string_869c
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_hash_function_461d9(this: *mut Self) -> *mut __unordered_map_hasher_string_3c4e {
        this as *mut __unordered_map_hasher_string_3c4e
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_027c {
        this as *mut __unordered_map_hasher_string_027c
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_usize_07aa {
        this as *mut __unordered_map_hasher_usize_07aa
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_Type_ba31 {
        this as *mut __unordered_map_hasher_Type_ba31
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_InlineCacheState { this as *mut hash_InlineCacheState }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_OpIndex { this as *mut hash_OpIndex }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_NodeType { this as *mut hash_NodeType }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __Cr_hash_MockJobHandle_ptr_649cb {
        this as *mut __Cr_hash_MockJobHandle_ptr_649cb
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __Cr_hash_MockJobHandle_ptr_73035 {
        this as *mut __Cr_hash_MockJobHandle_ptr_73035
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_CanonicalTypeIndex {
        this as *mut hash_CanonicalTypeIndex
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const hash_const_i8_ptr {
        this as *const hash_const_i8_ptr
    }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_string_39bf {
        this as *const __unordered_map_hasher_string_39bf
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_string_869c {
        this as *const __unordered_map_hasher_string_869c
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const hash_InlineCacheState {
        this as *const hash_InlineCacheState
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_92f5b(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_dfe58(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_89cd {
    #[inline]
    pub unsafe fn max_load_factor_const(this: *const Self) -> f32 { (*this).__max_load_factor_ }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_const_i8_ptr { this as *mut equal_to_const_i8_ptr }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_const_HeapEntry_ptr {
        this as *mut equal_to_const_HeapEntry_ptr
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_key_eq_5155c(this: *mut Self) -> *mut __unordered_map_equal_string_7c9c {
        this as *mut __unordered_map_equal_string_7c9c
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_5433 {
        this as *mut __unordered_map_equal_string_5433
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_key_eq_69d93(this: *mut Self) -> *mut __unordered_map_equal_string_e87e {
        this as *mut __unordered_map_equal_string_e87e
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_c963 {
        this as *mut __unordered_map_equal_string_c963
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_usize_ad71 {
        this as *mut __unordered_map_equal_usize_ad71
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_Type_16c6 {
        this as *mut __unordered_map_equal_Type_16c6
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_InlineCacheState { this as *mut equal_to_InlineCacheState }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_OpIndex { this as *mut equal_to_OpIndex }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_NodeType { this as *mut equal_to_NodeType }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __Cr_equal_to_MockJobHandle_ptr_adb94 {
        this as *mut __Cr_equal_to_MockJobHandle_ptr_adb94
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __Cr_equal_to_MockJobHandle_ptr_e8a19 {
        this as *mut __Cr_equal_to_MockJobHandle_ptr_e8a19
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_CanonicalTypeIndex {
        this as *mut equal_to_CanonicalTypeIndex
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const equal_to_const_i8_ptr {
        this as *const equal_to_const_i8_ptr
    }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_string_ed99 {
        this as *const __unordered_map_equal_string_ed99
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_string_5433 {
        this as *const __unordered_map_equal_string_5433
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const equal_to_InlineCacheState {
        this as *const equal_to_InlineCacheState
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3ee4 { this as *mut allocator_3ee4 }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c995 { this as *mut allocator_c995 }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_768f2(this: *mut Self) -> *mut allocator_a10f { this as *mut allocator_a10f }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5354 { this as *mut allocator_5354 }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_1011 { this as *mut allocator_1011 }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9b15 { this as *mut allocator_9b15 }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ac17 { this as *mut allocator_ac17 }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5241 { this as *mut allocator_5241 }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___hash_node_OpIndex_void_ptr {
        this as *mut allocator___hash_node_OpIndex_void_ptr
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___hash_node_NodeType_void_ptr {
        this as *mut allocator___hash_node_NodeType_void_ptr
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e69c { this as *mut allocator_e69c }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_bf54 { this as *mut allocator_bf54 }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_29d9 { this as *mut allocator_29d9 }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn __emplace_unique_const_i8_ptr(this: *mut Self, __args: *mut *const i8) -> pair_4c66 {
        __try_key_extraction_const_i8_ptr_86ef(
            __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792 { this_: this },
            __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn __emplace_unique_const_HeapEntry_ptr(this: *mut Self, __args: *mut *const HeapEntry) -> pair_50ce {
        __try_key_extraction_daeb(
            __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792 { this_: this },
            __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_89cd {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32_ref(
        this: *mut Self,
        __args: *const pair_const_i32_i32,
    ) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_11f3(
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792 { this_: this },
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_841 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_i32_ref(this: *mut Self, __args: *const pair_i32_i32) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_27a8(
            __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792 { this_: this },
            __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_841 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32(this: *mut Self, __args: *mut pair_const_i32_i32) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_969f(
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792 { this_: this },
            __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_841 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_i32(this: *mut Self, __args: *mut pair_i32_i32) -> pair_2ed6 {
        __try_key_extraction_i32_Lambda_Lambda_pair_i32_i32(
            __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792 { this_: this },
            __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_efee {
    #[inline]
    pub unsafe fn __emplace_unique_c759(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> pair_545e {
        __try_key_extraction_i32_Lambda_f80f(
            __hash_table_efee___emplace_unique_c759_Lambda_792 { this_: this },
            __hash_table_efee___emplace_unique_c759_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i8_ptr_bool(this: *mut Self, __args: *mut pair_i8_ptr_bool) -> pair_35fc {
        __try_key_extraction_string_Lambda_25f2(
            __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792 { this_: this },
            __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_i32(
        this: *mut Self,
        __args: *mut pair_const_string_i32,
    ) -> pair_ea30 {
        __try_key_extraction_string_Lambda_0722(
            __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792 { this_: this },
            __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn __emplace_unique_i8_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> pair_b786 {
        __try_key_extraction_string_Lambda_db8c(
            __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792 { this_: this },
            __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __emplace_unique_string_usize(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut usize,
    ) -> pair_d049 {
        __try_key_extraction_string_Lambda_071b(
            __hash_table_9907___emplace_unique_string_usize_Lambda_792 { this_: this },
            __hash_table_9907___emplace_unique_string_usize_Lambda_841 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn __emplace_unique_ee6b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_0754 {
        __try_key_extraction_string_Lambda_38de(
            __hash_table_b095___emplace_unique_ee6b_Lambda_792 { this_: this },
            __hash_table_b095___emplace_unique_ee6b_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_44bf {
    #[inline]
    pub unsafe fn __emplace_unique_b656(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_e6c8d,
        __args_3: *mut tuple,
    ) -> pair_2a48 {
        __try_key_extraction_u32_Lambda_b117(
            __hash_table_44bf___emplace_unique_b656_Lambda_792 { this_: this },
            __hash_table_44bf___emplace_unique_b656_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_usize_string(
        this: *mut Self,
        __args: *mut pair_const_usize_string,
    ) -> pair_229f {
        __try_key_extraction_usize_Lambda_390f(
            __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792 { this_: this },
            __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn __emplace_unique_1f7a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_Type_ref,
        __args_3: *mut tuple,
    ) -> pair_7ff3 {
        __try_key_extraction_Type_Lambda_7fe7(
            __hash_table_02c7___emplace_unique_1f7a_Lambda_792 { this_: this },
            __hash_table_02c7___emplace_unique_1f7a_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn __emplace_unique_InlineCacheState_ref(this: *mut Self, __args: *const InlineCacheState) -> pair_56a3 {
        __try_key_extraction_InlineCacheState_edfb(
            __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792 { this_: this },
            __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn __emplace_unique_OpIndex_ref(this: *mut Self, __args: *const OpIndex) -> pair_e0b7 {
        __try_key_extraction_OpIndex_Lambda_ce29(
            __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792 { this_: this },
            __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn __emplace_unique_NodeType_ref(this: *mut Self, __args: *const NodeType) -> pair_6492 {
        __try_key_extraction_NodeType_Lambda_4825(
            __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 { this_: this },
            __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn __emplace_unique_MockJobHandle_ptr(
        this: *mut Self,
        __args: *mut *mut MockPlatform_MockJobHandle,
    ) -> pair_6851 {
        __try_key_extraction_6785(
            __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792 { this_: this },
            __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn __emplace_unique_MockJobHandle_ptr(
        this: *mut Self,
        __args: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> pair_dbf7 {
        __try_key_extraction_0882(
            __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792 { this_: this },
            __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn __emplace_unique_CanonicalTypeIndex_ref(
        this: *mut Self,
        __args: *const CanonicalTypeIndex,
    ) -> pair_88e2 {
        __try_key_extraction_4889(
            __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792 { this_: this },
            __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 {
    pub this_: *mut __hash_table_NodeType_c645,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_44bf___emplace_unique_b656_Lambda_792 {
    pub this_: *mut __hash_table_44bf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9907___emplace_unique_string_usize_Lambda_792 {
    pub this_: *mut __hash_table_9907,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792 {
    pub this_: *mut __hash_table_92c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_02c7___emplace_unique_1f7a_Lambda_792 {
    pub this_: *mut __hash_table_02c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792 {
    pub this_: *mut __hash_table_const_i8_ptr_b7fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_efee___emplace_unique_c759_Lambda_792 {
    pub this_: *mut __hash_table_efee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792 {
    pub this_: *mut __hash_table_29a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792 {
    pub this_: *mut __hash_table_4677,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792 {
    pub this_: *mut __hash_table_1a75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792 {
    pub this_: *mut __hash_table_OpIndex_a08c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792 {
    pub this_: *mut __hash_table_1023,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792 {
    pub this_: *mut __hash_table_InlineCacheState_18e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792 {
    pub this_: *mut __hash_table_92d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_b095___emplace_unique_ee6b_Lambda_792 {
    pub this_: *mut __hash_table_b095,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792 {
    pub this_: *mut __hash_table_ccf1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792 {
    pub this_: *mut __hash_table_1c7b,
}

impl __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const i8, __args2: *mut *const i8) -> pair_4c66 {
        let hash: usize = (*__hash_table_const_i8_ptr_b7fa::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_const_i8_ptr_b7fa::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_a077>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_2838::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_a077::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_a077::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_a077::__hash(nd) == hash
                            && (*__hash_table_const_i8_ptr_b7fa::key_eq((*this).this_)).call(
                                *__hash_node_const_i8_ptr_void_ptr::__get_value(__hash_node_base_a077::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_const_i8_ptr_b7fa::__construct_node_hash_const_i8_ptr((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_const_i8_ptr_b7fa::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_const_i8_ptr_b7fa::max_load_factor((*this).this_)
                {
                    __hash_table_const_i8_ptr_b7fa::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_const_i8_ptr_b7fa::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_const_i8_ptr_b7fa::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_const_i8_ptr_b7fa::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_2838::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_a077::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_bdc0::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_a077::__ptr(unique_ptr_bdc0::get(&raw const h) as *mut __hash_node_base_a077);
                    // fix up __bucket_list_
                    *unique_ptr_2838::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_bdc0::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_2838::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_a077::__hash((*unique_ptr_bdc0::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_a077::__ptr(
                            unique_ptr_bdc0::get(&raw const h) as *mut __hash_node_base_a077
                        );
                    }
                } else {
                    (*unique_ptr_bdc0::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_bdc0::get(&raw const h) as *mut __hash_node_base_a077;
                }
                nd = unique_ptr_bdc0::release(&raw mut h) as *mut __hash_node_base_a077;
                // increment size
                let p_2 = __hash_table_const_i8_ptr_b7fa::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_4c66::new_5239(__hash_iterator_41bc::new(nd), inserted)
    }
}

impl __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const HeapEntry, __args2: *mut *const HeapEntry) -> pair_50ce {
        let hash: usize = (*__hash_table_92d1::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_92d1::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_f664>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_ca1f::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_f664::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f664::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_f664::__hash(nd) == hash
                            && (*__hash_table_92d1::key_eq((*this).this_)).call(
                                *__hash_node_const_HeapEntry_ptr_void_ptr::__get_value(
                                    __hash_node_base_f664::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_92d1::__construct_node_hash_const_HeapEntry_ptr((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_92d1::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_92d1::max_load_factor((*this).this_)
                {
                    __hash_table_92d1::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_92d1::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_92d1::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_92d1::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_ca1f::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_f664::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_7e6d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_f664::__ptr(unique_ptr_7e6d::get(&raw const h) as *mut __hash_node_base_f664);
                    // fix up __bucket_list_
                    *unique_ptr_ca1f::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_7e6d::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_ca1f::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_f664::__hash((*unique_ptr_7e6d::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_f664::__ptr(
                            unique_ptr_7e6d::get(&raw const h) as *mut __hash_node_base_f664
                        );
                    }
                } else {
                    (*unique_ptr_7e6d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_7e6d::get(&raw const h) as *mut __hash_node_base_f664;
                }
                nd = unique_ptr_7e6d::release(&raw mut h) as *mut __hash_node_base_f664;
                // increment size
                let p_2 = __hash_table_92d1::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_50ce::new_f241(__hash_iterator_83a0::new(nd), inserted)
    }
}

impl __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *const pair_const_i32_i32) -> pair_2ed6 {
        let hash: usize = (*__hash_table_89cd::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1f8b>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1f8b::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1f8b::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1f8b::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_))
                                .call(*__hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_89cd::__Cr___construct_node_hash_pair_const_i32_i32_ref_usize_pair_const_i32_i32_ref_1855_214ba((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1f8b::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1f8b::__ptr(unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b);
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1f8b::__hash((*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1f8b::__ptr(
                            unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b
                        );
                    }
                } else {
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base_1f8b;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::new_ba7f(__hash_iterator_a5d7::new___hash_node_base_1f8b_ptr(nd), inserted)
    }
}

impl __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *const pair_i32_i32) -> pair_2ed6 {
        let hash: usize = (*__hash_table_89cd::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1f8b>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1f8b::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1f8b::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1f8b::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_))
                                .call(*__hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_89cd::__construct_node_hash_pair_i32_i32_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1f8b::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1f8b::__ptr(unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b);
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1f8b::__hash((*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1f8b::__ptr(
                            unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b
                        );
                    }
                } else {
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base_1f8b;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::new_ba7f(__hash_iterator_a5d7::new___hash_node_base_1f8b_ptr(nd), inserted)
    }
}

impl __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut pair_const_i32_i32) -> pair_2ed6 {
        let hash: usize = (*__hash_table_89cd::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1f8b>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1f8b::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1f8b::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1f8b::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_))
                                .call(*__hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_89cd::__construct_node_hash_pair_const_i32_i32((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1f8b::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1f8b::__ptr(unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b);
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1f8b::__hash((*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1f8b::__ptr(
                            unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b
                        );
                    }
                } else {
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base_1f8b;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::new_ba7f(__hash_iterator_a5d7::new___hash_node_base_1f8b_ptr(nd), inserted)
    }
}

impl __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut pair_i32_i32) -> pair_2ed6 {
        let hash: usize = (*__hash_table_89cd::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_89cd::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1f8b>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1f8b::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1f8b::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1f8b::__hash(nd) == hash
                            && (*__hash_table_89cd::key_eq((*this).this_))
                                .call(*__hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_89cd::__construct_node_hash_pair_i32_i32((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_89cd::max_load_factor((*this).this_)
                {
                    __hash_table_89cd::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_89cd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_89cd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_89cd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1f8b::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1f8b::__ptr(unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b);
                    // fix up __bucket_list_
                    *unique_ptr_5bd6::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_5bd6::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1f8b::__hash((*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1f8b::__ptr(
                            unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b
                        );
                    }
                } else {
                    (*unique_ptr_b30e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b30e::get(&raw const h) as *mut __hash_node_base_1f8b;
                }
                nd = unique_ptr_b30e::release(&raw mut h) as *mut __hash_node_base_1f8b;
                // increment size
                let p_2 = __hash_table_89cd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2ed6::new_ba7f(__hash_iterator_a5d7::new___hash_node_base_1f8b_ptr(nd), inserted)
    }
}

impl __hash_table_efee___emplace_unique_c759_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_7cb02,
        __args2_4: *mut tuple,
    ) -> pair_545e {
        let hash: usize = (*__hash_table_efee::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_efee::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_e959>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_232c::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_e959::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_e959::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_e959::__hash(nd) == hash
                            && (*__hash_table_efee::key_eq((*this).this_))
                                .call(__hash_node_5591::__get_value(__hash_node_base_e959::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_efee::__construct_node_hash_3066((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_efee::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_efee::max_load_factor((*this).this_)
                {
                    __hash_table_efee::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_efee::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_efee::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_efee::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_232c::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_e959::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_cc8b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_e959::__ptr(unique_ptr_cc8b::get(&raw const h) as *mut __hash_node_base_e959);
                    // fix up __bucket_list_
                    *unique_ptr_232c::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_cc8b::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_232c::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_e959::__hash((*unique_ptr_cc8b::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_e959::__ptr(
                            unique_ptr_cc8b::get(&raw const h) as *mut __hash_node_base_e959
                        );
                    }
                } else {
                    (*unique_ptr_cc8b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_cc8b::get(&raw const h) as *mut __hash_node_base_e959;
                }
                nd = unique_ptr_cc8b::release(&raw mut h) as *mut __hash_node_base_e959;
                // increment size
                let p_2 = __hash_table_efee::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_545e::new_0326(__hash_iterator_ece2::new(nd), inserted)
    }
}

impl __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_const_string_i32) -> pair_ea30 {
        let hash: usize = (*__hash_table_1c7b::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_1c7b::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_fafc>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_c200::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_fafc::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_fafc::__hash(nd) == hash
                            && (*__hash_table_1c7b::key_eq((*this).this_))
                                .call(__hash_node_7495::__get_value(__hash_node_base_fafc::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_1c7b::__construct_node_hash_pair_const_string_i32((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_1c7b::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1c7b::max_load_factor((*this).this_)
                {
                    __hash_table_1c7b::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1c7b::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1c7b::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1c7b::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_c200::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_fafc::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_6316::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_fafc::__ptr(unique_ptr_6316::get(&raw const h) as *mut __hash_node_base_fafc);
                    // fix up __bucket_list_
                    *unique_ptr_c200::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_6316::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_c200::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_fafc::__hash((*unique_ptr_6316::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_fafc::__ptr(
                            unique_ptr_6316::get(&raw const h) as *mut __hash_node_base_fafc
                        );
                    }
                } else {
                    (*unique_ptr_6316::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_6316::get(&raw const h) as *mut __hash_node_base_fafc;
                }
                nd = unique_ptr_6316::release(&raw mut h) as *mut __hash_node_base_fafc;
                // increment size
                let p_1 = __hash_table_1c7b::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_ea30::new_3a12(__hash_iterator_d41a::new___hash_node_base_fafc_ptr(nd), inserted)
    }
}

impl __hash_table_9907___emplace_unique_string_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut usize,
    ) -> pair_d049 {
        let hash: usize =
            (*__hash_table_9907::__Cr_hash_function_461d9((*this).this_)).__Cr_call_string_ref_const_eb9fa(__key);
        let mut bc = __hash_table_9907::__Cr_bucket_count_const_26284((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_5e66>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_5e66::__Cr___hash_const_f8c00(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_5e66::__Cr___hash_const_f8c00(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_5e66::__Cr___hash_const_f8c00(nd) == hash
                            && (*__hash_table_9907::__Cr_key_eq_69d93((*this).this_))
                                .__Cr_call_pair_const_string_usize_ref_string_ref_const_2d07f(
                                    __hash_node_5ff8::__Cr___get_value_901be(
                                        __hash_node_base_5e66::__Cr___upcast_e5722(nd),
                                    ),
                                    __key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_9907::__construct_node_hash_string_usize((*this).this_, hash, __args2, __args2_3);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_9907::__Cr_size_51a7e((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9907::__Cr_max_load_factor_dfe58((*this).this_)
                {
                    __hash_table_9907::__Cr___rehash_unique_usize_f209d(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_9907::__Cr_size_51a7e((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9907::__Cr_max_load_factor_dfe58((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9907::__Cr_bucket_count_const_26284((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_5e66::__Cr___ptr_7338b(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_297a::__Cr_op_arrow_const_6f5b8(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_5e66::__Cr___ptr_7338b(unique_ptr_297a::__Cr_get_const_4399f(
                        &raw const h,
                    )
                        as *mut __hash_node_base_5e66);
                    // fix up __bucket_list_
                    *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_297a::__Cr_op_arrow_const_6f5b8(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_5e66::__Cr___hash_const_f8c00(
                                    (*unique_ptr_297a::__Cr_op_arrow_const_6f5b8(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_5e66::__Cr___ptr_7338b(
                            unique_ptr_297a::__Cr_get_const_4399f(&raw const h) as *mut __hash_node_base_5e66,
                        );
                    }
                } else {
                    (*unique_ptr_297a::__Cr_op_arrow_const_6f5b8(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_297a::__Cr_get_const_4399f(&raw const h) as *mut __hash_node_base_5e66;
                }
                nd = unique_ptr_297a::__Cr_release_61b30(&raw mut h) as *mut __hash_node_base_5e66;
                // increment size
                let p_1 = __hash_table_9907::__Cr_size_51a7e((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d049::new_e245(__hash_iterator_0631::__Cr_new___hash_node_base_5e66_ptr_7761c(nd), inserted)
    }
}

impl __hash_table_b095___emplace_unique_ee6b_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_0754 {
        let hash: usize = (*__hash_table_b095::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_b095::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1b82>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_294b::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1b82::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1b82::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1b82::__hash(nd) == hash
                            && (*__hash_table_b095::key_eq((*this).this_))
                                .call(__hash_node_55b8::__get_value(__hash_node_base_1b82::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_b095::__construct_node_hash_0733((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_b095::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_b095::max_load_factor((*this).this_)
                {
                    __hash_table_b095::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_b095::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_b095::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_b095::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_294b::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1b82::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_4c80_24c80::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_1b82::__ptr(
                        __Cr_unique_ptr_4c80_24c80::get(&raw const h) as *mut __hash_node_base_1b82
                    );
                    // fix up __bucket_list_
                    *unique_ptr_294b::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*__Cr_unique_ptr_4c80_24c80::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_294b::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1b82::__hash(
                                    (*__Cr_unique_ptr_4c80_24c80::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_1b82::__ptr(
                            __Cr_unique_ptr_4c80_24c80::get(&raw const h) as *mut __hash_node_base_1b82
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_4c80_24c80::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_4c80_24c80::get(&raw const h) as *mut __hash_node_base_1b82;
                }
                nd = __Cr_unique_ptr_4c80_24c80::release(&raw mut h) as *mut __hash_node_base_1b82;
                // increment size
                let p_1 = __hash_table_b095::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_0754::new_1551(__hash_iterator_fa54::new(nd), inserted)
    }
}

impl __hash_table_44bf___emplace_unique_b656_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_e6c8d,
        __args2_4: *mut tuple,
    ) -> pair_2a48 {
        let hash: usize = (*__hash_table_44bf::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_44bf::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1586>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_0956::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1586::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1586::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1586::__hash(nd) == hash
                            && (*__hash_table_44bf::key_eq((*this).this_))
                                .call(__hash_node_54bb::__get_value(__hash_node_base_1586::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_44bf::__construct_node_hash_bec2((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_44bf::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_44bf::max_load_factor((*this).this_)
                {
                    __hash_table_44bf::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_44bf::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_44bf::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_44bf::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0956::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1586::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_6590::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1586::__ptr(unique_ptr_6590::get(&raw const h) as *mut __hash_node_base_1586);
                    // fix up __bucket_list_
                    *unique_ptr_0956::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_6590::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0956::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1586::__hash((*unique_ptr_6590::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1586::__ptr(
                            unique_ptr_6590::get(&raw const h) as *mut __hash_node_base_1586
                        );
                    }
                } else {
                    (*unique_ptr_6590::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_6590::get(&raw const h) as *mut __hash_node_base_1586;
                }
                nd = unique_ptr_6590::release(&raw mut h) as *mut __hash_node_base_1586;
                // increment size
                let p_2 = __hash_table_44bf::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2a48::new_7d9d(__hash_iterator_8551::new(nd), inserted)
    }
}

impl __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *mut pair_const_usize_string) -> pair_229f {
        let hash: usize = (*__hash_table_4677::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_4677::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_0efd>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_1310::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_0efd::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0efd::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_0efd::__hash(nd) == hash
                            && (*__hash_table_4677::key_eq((*this).this_))
                                .call(__hash_node_3016::__get_value(__hash_node_base_0efd::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_4677::__construct_node_hash_pair_const_usize_string((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_4677::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_4677::max_load_factor((*this).this_)
                {
                    __hash_table_4677::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_4677::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_4677::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_4677::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_1310::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_0efd::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_6409_76409::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_0efd::__ptr(
                        __Cr_unique_ptr_6409_76409::get(&raw const h) as *mut __hash_node_base_0efd
                    );
                    // fix up __bucket_list_
                    *unique_ptr_1310::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*__Cr_unique_ptr_6409_76409::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_1310::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_0efd::__hash(
                                    (*__Cr_unique_ptr_6409_76409::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_0efd::__ptr(
                            __Cr_unique_ptr_6409_76409::get(&raw const h) as *mut __hash_node_base_0efd
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_6409_76409::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_6409_76409::get(&raw const h) as *mut __hash_node_base_0efd;
                }
                nd = __Cr_unique_ptr_6409_76409::release(&raw mut h) as *mut __hash_node_base_0efd;
                // increment size
                let p_2 = __hash_table_4677::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_229f::new_2c82(__hash_iterator_677f::new(nd), inserted)
    }
}

impl __hash_table_02c7___emplace_unique_1f7a_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Script_Type,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_Type_ref,
        __args2_4: *mut tuple,
    ) -> pair_7ff3 {
        let hash: usize = (*__hash_table_02c7::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_02c7::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_6bce>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *__Cr_unique_ptr_c280_fc280::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_6bce::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_6bce::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_6bce::__hash(nd) == hash
                            && (*__hash_table_02c7::key_eq((*this).this_))
                                .call(*__hash_node_85c7::__get_value(__hash_node_base_6bce::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_02c7::__construct_node_hash_f116((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_02c7::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_02c7::max_load_factor((*this).this_)
                {
                    __hash_table_02c7::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_02c7::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_02c7::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_02c7::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_c280_fc280::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_6bce::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b28d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_6bce::__ptr(unique_ptr_b28d::get(&raw const h) as *mut __hash_node_base_6bce);
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_c280_fc280::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b28d::op_arrow(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_c280_fc280::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_6bce::__hash((*unique_ptr_b28d::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_6bce::__ptr(
                            unique_ptr_b28d::get(&raw const h) as *mut __hash_node_base_6bce
                        );
                    }
                } else {
                    (*unique_ptr_b28d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b28d::get(&raw const h) as *mut __hash_node_base_6bce;
                }
                nd = unique_ptr_b28d::release(&raw mut h) as *mut __hash_node_base_6bce;
                // increment size
                let p_2 = __hash_table_02c7::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_7ff3::new_d2a3(__hash_iterator_25b4::new(nd), inserted)
    }
}

impl __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const InlineCacheState,
        __args2: *const InlineCacheState,
    ) -> pair_56a3 {
        let hash: usize = (*(__hash_table_InlineCacheState_18e2::hash_function((*this).this_)
            as *const __hash_impl_InlineCacheState))
            .call(*__key);
        let mut bc = __hash_table_InlineCacheState_18e2::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_5825>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_0ab3::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_5825::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5825::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_5825::__hash(nd) == hash
                            && (*__hash_table_InlineCacheState_18e2::key_eq((*this).this_)).call(
                                *__hash_node_InlineCacheState_void_ptr::__get_value(__hash_node_base_5825::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_InlineCacheState_18e2::__construct_node_hash_InlineCacheState_ref(
                    (*this).this_,
                    hash,
                    __args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_InlineCacheState_18e2::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_InlineCacheState_18e2::max_load_factor((*this).this_)
                {
                    __hash_table_InlineCacheState_18e2::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_InlineCacheState_18e2::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_InlineCacheState_18e2::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_InlineCacheState_18e2::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0ab3::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_5825::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_750e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_5825::__ptr(unique_ptr_750e::get(&raw const h) as *mut __hash_node_base_5825);
                    // fix up __bucket_list_
                    *unique_ptr_0ab3::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_750e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0ab3::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_5825::__hash((*unique_ptr_750e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_5825::__ptr(
                            unique_ptr_750e::get(&raw const h) as *mut __hash_node_base_5825
                        );
                    }
                } else {
                    (*unique_ptr_750e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_750e::get(&raw const h) as *mut __hash_node_base_5825;
                }
                nd = unique_ptr_750e::release(&raw mut h) as *mut __hash_node_base_5825;
                // increment size
                let p_2 = __hash_table_InlineCacheState_18e2::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_56a3::new_d6c8(__hash_iterator_18ce::new(nd), inserted)
    }
}

impl __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const OpIndex, __args2: *const OpIndex) -> pair_e0b7 {
        let hash: usize = (*__hash_table_OpIndex_a08c::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_OpIndex_a08c::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_OpIndex_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_e2f1::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_OpIndex_a08c::key_eq((*this).this_)).call(
                                *__hash_node_OpIndex_void_ptr::__get_value(
                                    __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_OpIndex_a08c::__construct_node_hash_OpIndex_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_OpIndex_a08c::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_OpIndex_a08c::max_load_factor((*this).this_)
                {
                    __hash_table_OpIndex_a08c::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_OpIndex_a08c::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_OpIndex_a08c::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_OpIndex_a08c::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_e2f1::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(
                        &raw mut (*(*this).this_).__first_node_,
                    );
                    (*unique_ptr_9e86::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(unique_ptr_9e86::get(&raw const h)
                            as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr);
                    // fix up __bucket_list_
                    *unique_ptr_e2f1::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_9e86::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_e2f1::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(
                                    (*unique_ptr_9e86::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(
                            unique_ptr_9e86::get(&raw const h)
                                as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_9e86::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        unique_ptr_9e86::get(&raw const h) as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr;
                }
                nd = unique_ptr_9e86::release(&raw mut h) as *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_OpIndex_a08c::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e0b7::new_fad7(__hash_iterator___hash_node_OpIndex_void_ptr_ptr::new(nd), inserted)
    }
}

impl __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const NodeType, __args2: *const NodeType) -> pair_6492 {
        let hash: usize =
            (*(__hash_table_NodeType_c645::hash_function((*this).this_) as *const __hash_impl_NodeType)).call(*__key);
        let mut bc = __hash_table_NodeType_c645::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_4205>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_37f9::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_4205::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_4205::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_4205::__hash(nd) == hash
                            && (*__hash_table_NodeType_c645::key_eq((*this).this_)).call(
                                *__hash_node_NodeType_void_ptr::__get_value(__hash_node_base_4205::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_NodeType_c645::__construct_node_hash_NodeType_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_NodeType_c645::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_NodeType_c645::max_load_factor((*this).this_)
                {
                    __hash_table_NodeType_c645::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_NodeType_c645::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_NodeType_c645::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_NodeType_c645::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_37f9::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_4205::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_d789::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_4205::__ptr(unique_ptr_d789::get(&raw const h) as *mut __hash_node_base_4205);
                    // fix up __bucket_list_
                    *unique_ptr_37f9::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_d789::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_37f9::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_4205::__hash((*unique_ptr_d789::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_4205::__ptr(
                            unique_ptr_d789::get(&raw const h) as *mut __hash_node_base_4205
                        );
                    }
                } else {
                    (*unique_ptr_d789::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_d789::get(&raw const h) as *mut __hash_node_base_4205;
                }
                nd = unique_ptr_d789::release(&raw mut h) as *mut __hash_node_base_4205;
                // increment size
                let p_2 = __hash_table_NodeType_c645::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_6492::new_796e(__hash_iterator_4dd6::new(nd), inserted)
    }
}

impl __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut MockPlatform_MockJobHandle,
        __args2: *mut *mut MockPlatform_MockJobHandle,
    ) -> pair_6851 {
        let hash: usize = (*__hash_table_1a75::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_1a75::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_b491>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_fe27::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_b491::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_b491::__hash(nd) == hash
                            && (*__hash_table_1a75::key_eq((*this).this_)).call(
                                *__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294::__get_value(
                                    __hash_node_base_b491::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_1a75::__construct_node_hash_MockJobHandle_ptr((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_1a75::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1a75::max_load_factor((*this).this_)
                {
                    __hash_table_1a75::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1a75::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1a75::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1a75::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_fe27::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_b491::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_3bde::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_b491::__ptr(unique_ptr_3bde::get(&raw const h) as *mut __hash_node_base_b491);
                    // fix up __bucket_list_
                    *unique_ptr_fe27::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_3bde::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_fe27::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_b491::__hash((*unique_ptr_3bde::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_b491::__ptr(
                            unique_ptr_3bde::get(&raw const h) as *mut __hash_node_base_b491
                        );
                    }
                } else {
                    (*unique_ptr_3bde::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_3bde::get(&raw const h) as *mut __hash_node_base_b491;
                }
                nd = unique_ptr_3bde::release(&raw mut h) as *mut __hash_node_base_b491;
                // increment size
                let p_2 = __hash_table_1a75::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_6851::new_7f55(__hash_iterator_9625::new(nd), inserted)
    }
}

impl __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
        __args2: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> pair_dbf7 {
        let hash: usize = (*__hash_table_ccf1::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_ccf1::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_8d7a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_1837::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_8d7a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_8d7a::__hash(nd) == hash
                            && (*__hash_table_ccf1::key_eq((*this).this_)).call(
                                *__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d::__get_value(
                                    __hash_node_base_8d7a::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_ccf1::__construct_node_hash_MockJobHandle_ptr((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_ccf1::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_ccf1::max_load_factor((*this).this_)
                {
                    __hash_table_ccf1::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_ccf1::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_ccf1::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_ccf1::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_1837::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_8d7a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_8b0b_18b0b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_8d7a::__ptr(
                        __Cr_unique_ptr_8b0b_18b0b::get(&raw const h) as *mut __hash_node_base_8d7a
                    );
                    // fix up __bucket_list_
                    *unique_ptr_1837::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*__Cr_unique_ptr_8b0b_18b0b::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_1837::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_8d7a::__hash(
                                    (*__Cr_unique_ptr_8b0b_18b0b::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_8d7a::__ptr(
                            __Cr_unique_ptr_8b0b_18b0b::get(&raw const h) as *mut __hash_node_base_8d7a
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_8b0b_18b0b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_8b0b_18b0b::get(&raw const h) as *mut __hash_node_base_8d7a;
                }
                nd = __Cr_unique_ptr_8b0b_18b0b::release(&raw mut h) as *mut __hash_node_base_8d7a;
                // increment size
                let p_2 = __hash_table_ccf1::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_dbf7::new_2a48(__hash_iterator_2bb7::new(nd), inserted)
    }
}

impl __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const CanonicalTypeIndex,
        __args2: *const CanonicalTypeIndex,
    ) -> pair_88e2 {
        let hash: usize = (*__hash_table_1023::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_1023::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_f396>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_0e9e::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_f396::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f396::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_f396::__hash(nd) == hash
                            && (*__hash_table_1023::key_eq((*this).this_)).call(
                                *__hash_node_CanonicalTypeIndex_void_ptr::__get_value(__hash_node_base_f396::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_1023::__construct_node_hash_CanonicalTypeIndex_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_1023::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1023::max_load_factor((*this).this_)
                {
                    __hash_table_1023::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1023::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1023::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1023::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0e9e::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_f396::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_1f5f_81f5f::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_f396::__ptr(
                        __Cr_unique_ptr_1f5f_81f5f::get(&raw const h) as *mut __hash_node_base_f396
                    );
                    // fix up __bucket_list_
                    *unique_ptr_0e9e::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*__Cr_unique_ptr_1f5f_81f5f::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0e9e::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_f396::__hash(
                                    (*__Cr_unique_ptr_1f5f_81f5f::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_f396::__ptr(
                            __Cr_unique_ptr_1f5f_81f5f::get(&raw const h) as *mut __hash_node_base_f396
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_1f5f_81f5f::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_1f5f_81f5f::get(&raw const h) as *mut __hash_node_base_f396;
                }
                nd = __Cr_unique_ptr_1f5f_81f5f::release(&raw mut h) as *mut __hash_node_base_f396;
                // increment size
                let p_2 = __hash_table_1023::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_88e2::new_4a8f(__hash_iterator_c526::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_841 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_841 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_841 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_841 {
    pub this_: *mut __hash_table_89cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841 {
    pub this_: *mut __hash_table_NodeType_c645,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_44bf___emplace_unique_b656_Lambda_841 {
    pub this_: *mut __hash_table_44bf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9907___emplace_unique_string_usize_Lambda_841 {
    pub this_: *mut __hash_table_9907,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841 {
    pub this_: *mut __hash_table_92c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_02c7___emplace_unique_1f7a_Lambda_841 {
    pub this_: *mut __hash_table_02c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_841 {
    pub this_: *mut __hash_table_const_i8_ptr_b7fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_efee___emplace_unique_c759_Lambda_841 {
    pub this_: *mut __hash_table_efee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841 {
    pub this_: *mut __hash_table_29a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841 {
    pub this_: *mut __hash_table_4677,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_841 {
    pub this_: *mut __hash_table_1a75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841 {
    pub this_: *mut __hash_table_OpIndex_a08c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841 {
    pub this_: *mut __hash_table_1023,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_841 {
    pub this_: *mut __hash_table_InlineCacheState_18e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_841 {
    pub this_: *mut __hash_table_92d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_b095___emplace_unique_ee6b_Lambda_841 {
    pub this_: *mut __hash_table_b095,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_841 {
    pub this_: *mut __hash_table_ccf1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841 {
    pub this_: *mut __hash_table_1c7b,
}

impl __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args2: *mut pair_i8_ptr_bool) -> pair_35fc {
        let mut h = __hash_table_29a1::__construct_node_pair_i8_ptr_bool((*this).this_, __args2);
        let ___h = rt::guard(&raw mut h);
        let r =
            __hash_table_29a1::__node_insert_unique((*this).this_, unique_ptr_1e5d::__Cr_get_const_21526(&raw const h));
        if r.second {
            unique_ptr_1e5d::__Cr_release_88a09(&raw mut h);
        }
        r
    }
}

impl __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args2: *mut *const i8, __args2_2: *mut *mut rt::c_void) -> pair_b786 {
        let mut h = __hash_table_92c2::__construct_node_i8_ptr_ref_mutrtcvoid((*this).this_, __args2, __args2_2);
        let ___h = rt::guard(&raw mut h);
        let r = __hash_table_92c2::__node_insert_unique((*this).this_, unique_ptr_4317::get(&raw const h));
        if r.second {
            unique_ptr_4317::release(&raw mut h);
        }
        r
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_1ab68(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_ca453(this, __n);
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_f209d(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_265f5(this, __n);
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __reserve_unique(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_unique_usize_51eae(
            this,
            rt::f32_to_usize(__math_ceil_f32_c1fa4(__n as f32 / *Self::__Cr_max_load_factor_5eabb(this))),
        );
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_6710::size_const(unique_ptr_2838::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_1228::size_const(unique_ptr_ca1f::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_d2b78(this: *const Self) -> usize {
        __bucket_list_deallocator_a69a::__Cr_size_const_fea8c(unique_ptr_6821::__Cr_get_deleter_const_21a68(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_b97f::size_const(__Cr_unique_ptr_9516_a9516::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_26284(this: *const Self) -> usize {
        __bucket_list_deallocator_b6cf::__Cr_size_const_ae35f(unique_ptr_ff13::__Cr_get_deleter_const_948db(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_e942::size_const(unique_ptr_294b::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_9073::size_const(unique_ptr_1310::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_dc50::size_const(__Cr_unique_ptr_c280_fc280::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_20a0::size_const(unique_ptr_0ab3::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_e46d::size_const(unique_ptr_e2f1::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_830e::size_const(unique_ptr_37f9::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_9dc0::size_const(unique_ptr_fe27::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_816f::size_const(unique_ptr_1837::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_6a78::size_const(unique_ptr_0e9e::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_const_i8_ptr_void_ptr) {
        let alloc_: *mut allocator_3ee4 = Self::__node_alloc(this);
        allocator_traits_76c9::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_const_HeapEntry_ptr_void_ptr) {
        let alloc_: *mut allocator_c995 = Self::__node_alloc(this);
        allocator_traits_5448::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_e83b) {
        let alloc_: *mut allocator_5354 = Self::__node_alloc(this);
        allocator_traits_e350::destroy_3fda(*alloc_, __hash_node_e83b::__get_value(__nd));
        __destroy_at_ffc6(__to_address_6a74(__nd));
        allocator_traits_e350::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_55b8) {
        let alloc_: *mut allocator_1011 = Self::__node_alloc(this);
        allocator_traits_0f2d::destroy_pair_const_string_CachedKey_0(*alloc_, __hash_node_55b8::__get_value(__nd));
        __destroy_at_45f3(__to_address_a825(__nd));
        allocator_traits_0f2d::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_3016) {
        let alloc_: *mut allocator_9b15 = Self::__node_alloc(this);
        allocator_traits_5f42::destroy_pair_const_usize_string_0(*alloc_, __hash_node_3016::__get_value(__nd));
        __destroy_at_308c(__to_address_bde8(__nd));
        allocator_traits_5f42::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_1382 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_7511) {
        let alloc_: *mut allocator_0a7c = Self::__node_alloc(this);
        allocator_traits_d652::destroy_pair_const_usize_vector_usize_0(*alloc_, __hash_node_7511::__get_value(__nd));
        __destroy_at_a850(__to_address_e616(__nd));
        allocator_traits_d652::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_85c7) {
        let alloc_: *mut allocator_ac17 = Self::__node_alloc(this);
        allocator_traits_4135::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_InlineCacheState_void_ptr) {
        let alloc_: *mut allocator_5241 = Self::__node_alloc(this);
        allocator_traits_395e::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_OpIndex_void_ptr) {
        let alloc_: *mut allocator___hash_node_OpIndex_void_ptr = Self::__node_alloc(this);
        allocator_traits_9ce5::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_NodeType_void_ptr) {
        let alloc_: *mut allocator___hash_node_NodeType_void_ptr = Self::__node_alloc(this);
        allocator_traits_81fa::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294) {
        let alloc_: *mut allocator_e69c = Self::__node_alloc(this);
        allocator_traits_8100::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d) {
        let alloc_: *mut allocator_bf54 = Self::__node_alloc(this);
        allocator_traits_61b7::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_CanonicalTypeIndex_void_ptr) {
        let alloc_: *mut allocator_29d9 = Self::__node_alloc(this);
        allocator_traits_85af::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_a077) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_a077::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_f664) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_f664::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_ff68) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_ff68::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_1b82) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_1b82::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_0efd) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_0efd::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_1382 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_4bd9) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_4bd9::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_6bce) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_6bce::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_5825) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_5825::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn __deallocate_node_list(
        this: *mut Self,
        mut __np: *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_4205) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_4205::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_b491) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_b491::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_8d7a) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_8d7a::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_f396) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_f396::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_89cd {
    #[inline]
    pub unsafe fn __assign_value_0981(this: *mut Self, __lhs: *mut pair_const_i32_i32, __rhs: *mut pair_const_i32_i32) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_2838::new_4e9a(),
            __first_node_: __hash_node_base_a077::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_ca1f::new_3708(),
            __first_node_: __hash_node_base_f664::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_new_581f3() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_6821::new_43f9(),
            __first_node_: __hash_node_base_5ed9::__Cr_new_b0384(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_1461::__Cr_new_23f6e();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_7c9c::__Cr_new_2cde4();
        this
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: __Cr_unique_ptr_9516_a9516::new_473d(),
            __first_node_: __hash_node_base_ff68::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_869c::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_5433::new();
        this
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_294b::new_7d12(),
            __first_node_: __hash_node_base_1b82::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_027c::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_c963::new();
        this
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_1310::new_7bd1(),
            __first_node_: __hash_node_base_0efd::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_usize_07aa::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_usize_ad71::new();
        this
    }
}

impl __hash_table_02c7 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: __Cr_unique_ptr_c280_fc280::new_7eaa(),
            __first_node_: __hash_node_base_6bce::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_Type_ba31::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_Type_16c6::new();
        this
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_0ab3::new_cbe6(),
            __first_node_: __hash_node_base_5825::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_OpIndex_a08c {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_e2f1::new_49af(),
            __first_node_: __hash_node_base___hash_node_OpIndex_void_ptr_ptr::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_37f9::new_31a4(),
            __first_node_: __hash_node_base_4205::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_fe27::new_d55f(),
            __first_node_: __hash_node_base_b491::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_1837::new_553a(),
            __first_node_: __hash_node_base_8d7a::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_1023 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_0e9e::new_b347(),
            __first_node_: __hash_node_base_f396::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_2838::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_92d1 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_ca1f::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_ff8a {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_d90d::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_1b2b {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_14b6::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_ee0a {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_3551::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_fd44 {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_670d::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_b6ed {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_250e::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_d300 {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_7d0b::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_ee5b {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_2673::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_92c2 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        __Cr_unique_ptr_9516_a9516::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_b095 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_294b::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_93fc {
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_3a8a::dtor(&raw mut (*this).__bucket_list_); }
}

impl __hash_table_4677 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_1310::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_1382 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_408d::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_02c7 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        __Cr_unique_ptr_c280_fc280::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_InlineCacheState_18e2 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_0ab3::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_OpIndex_a08c {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_e2f1::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_NodeType_c645 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_37f9::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_1a75 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_fe27::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_1837::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_1023 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_0e9e::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_89cd {
    pub unsafe fn op_assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        __unordered_map_hasher_i32_59a3::op_assign(Self::hash_function(this), *Self::hash_function_const(__other));
        __unordered_map_equal_i32_7bb9::op_assign(Self::key_eq(this), *Self::key_eq_const(__other));
        *Self::max_load_factor(this) = Self::max_load_factor_const(__other);
        if Self::size_const(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del: *mut __bucket_list_deallocator_1612 =
                unique_ptr_5bd6::get_deleter(&raw mut (*this).__bucket_list_);
            unique_ptr_5bd6::reset_af23(
                &raw mut (*this).__bucket_list_,
                allocator_traits_830d::allocate(__bucket_list_deallocator_1612::__alloc(bucket_list_del), bucket_count),
            );
            *__bucket_list_deallocator_1612::size(bucket_list_del) = bucket_count;
        }
        fill_n_7552(
            unique_ptr_5bd6::get(&raw const (*this).__bucket_list_),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node_.__next_.is_null() {
            Self::__copy_construct(this, (*__other).__first_node_.__next_);
            (*this).__size_ = Self::size_const(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node_.__next_;
        let mut own_iter = __hash_node_base_1f8b::__ptr(&raw mut (*this).__first_node_);
        let next = __hash_node_base_1f8b::__upcast((*own_iter).__next_);
        Self::__assign_value_0981(
            this,
            __hash_node_54df::__get_value(next),
            __hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(other_iter)),
        );
        (*next).__hash_ = __hash_node_base_1f8b::__hash(other_iter);
        let mut current_chash =
            __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1f8b::__hash((*own_iter).__next_), bucket_count);
        *unique_ptr_5bd6::op_index(&raw const (*this).__bucket_list_, current_chash) = own_iter;
        other_iter = (*other_iter).__next_;
        own_iter = (*own_iter).__next_;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next_.is_null() {
            let next_2 = __hash_node_base_1f8b::__upcast((*own_iter).__next_);
            Self::__assign_value_0981(
                this,
                __hash_node_54df::__get_value(next_2),
                __hash_node_54df::__get_value(__hash_node_base_1f8b::__upcast(other_iter)),
            );
            (*next_2).__hash_ = __hash_node_base_1f8b::__hash(other_iter);
            let new_chash = __Cr___constrain_hash_usize_usize_de357((*next_2).__hash_, bucket_count);
            if new_chash != current_chash {
                *unique_ptr_5bd6::op_index(&raw const (*this).__bucket_list_, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next_;
            own_iter = (*own_iter).__next_;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next_.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next_);
            (*own_iter).__next_ = std::ptr::null_mut::<__hash_node_base_1f8b>();
        } else {
            Self::__copy_construct___hash_node_base_1f8b_ptr(this, other_iter, own_iter, current_chash);
        }
        (*this).__size_ = Self::size_const(__other);
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_a5d7 {
        __hash_iterator_a5d7::new___hash_node_base_1f8b_ptr((*this).__first_node_.__next_)
    }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_d41a {
        __hash_iterator_d41a::new___hash_node_base_fafc_ptr((*this).__first_node_.__next_)
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_17f6 {
        __hash_iterator_17f6::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_677f {
        __hash_iterator_677f::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_4dd6 {
        __hash_iterator_4dd6::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_9625 {
        __hash_iterator_9625::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_2bb7 {
        __hash_iterator_2bb7::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_92d1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_83a0 {
        __hash_iterator_83a0::new(std::ptr::null_mut::<__hash_node_base_f664>())
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_17f6 {
        __hash_iterator_17f6::new(std::ptr::null_mut::<__hash_node_base_ff68>())
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_end_dd58d(this: *mut Self) -> __hash_iterator_0631 {
        __hash_iterator_0631::__Cr_new___hash_node_base_5e66_ptr_7761c(std::ptr::null_mut::<__hash_node_base_5e66>())
    }
}

impl __hash_table_b095 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_fa54 {
        __hash_iterator_fa54::new(std::ptr::null_mut::<__hash_node_base_1b82>())
    }
}

impl __hash_table_4677 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_677f {
        __hash_iterator_677f::new(std::ptr::null_mut::<__hash_node_base_0efd>())
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator___hash_node_string_void_ptr_ptr {
        __hash_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_250cc(
            std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>(),
        )
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_18ce {
        __hash_iterator_18ce::new(std::ptr::null_mut::<__hash_node_base_5825>())
    }
}

impl __hash_table_NodeType_c645 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_4dd6 {
        __hash_iterator_4dd6::new(std::ptr::null_mut::<__hash_node_base_4205>())
    }
}

impl __hash_table_1a75 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_9625 {
        __hash_iterator_9625::new(std::ptr::null_mut::<__hash_node_base_b491>())
    }
}

impl __hash_table_ccf1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_2bb7 {
        __hash_iterator_2bb7::new(std::ptr::null_mut::<__hash_node_base_8d7a>())
    }
}

impl __hash_table_89cd {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_const_iterator_2b57 {
        __hash_const_iterator_2b57::new___hash_node_base_1f8b_ptr((*this).__first_node_.__next_)
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_const_iterator_84fe {
        __hash_const_iterator_84fe::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_51f7f((*this).__first_node_.__next_)
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_5ee0 {
        __hash_const_iterator_5ee0::new___hash_node_base_a077_ptr(std::ptr::null_mut::<__hash_node_base_a077>())
    }
}

impl __hash_table_1c7b {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_539c {
        __hash_const_iterator_539c::new___hash_node_base_fafc_ptr(std::ptr::null_mut::<__hash_node_base_fafc>())
    }
}

impl __hash_table_92c2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_84fe {
        __hash_const_iterator_84fe::new(std::ptr::null_mut::<__hash_node_base_ff68>())
    }
}

impl __hash_table_InlineCacheState_18e2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_a657 {
        __hash_const_iterator_a657::new___hash_node_base_5825_ptr(std::ptr::null_mut::<__hash_node_base_5825>())
    }
}

impl __hash_table_89cd {
    pub unsafe fn clear(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base_1f8b>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *unique_ptr_5bd6::op_index(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base_1f8b>();
            }
            *Self::size(this) = 0;
        }
    }
}

impl __hash_table_29a1 {
    // Prepare the container for an insertion of the value __value with the hash
    // __hash. This does a lookup into the container to see if __value is already
    // present, and performs a rehash if necessary. Returns a pointer to the
    // existing element if it exists, otherwise nullptr.
    //
    // Note that this function does forward exceptions if key_eq() throws, and never
    // mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair_const_string_bool,
    ) -> *mut __hash_node_base_5ed9 {
        let bc = Self::__Cr_bucket_count_const_d2b78(this);
        if bc != 0 {
            let chash = __Cr___constrain_hash_usize_usize_de357(__hash, bc);
            let mut ndptr = *unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next_;
                while !ndptr.is_null()
                    && (__hash_node_base_5ed9::__Cr___hash_const_80503(ndptr) == __hash
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base_5ed9::__Cr___hash_const_80503(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_5ed9::__Cr___hash_const_80503(ndptr) == __hash
                        && (*Self::__Cr_key_eq_5155c(this)).call_pair_const_string_bool_ref(
                            __hash_node_0dda::__Cr___get_value_68337(__hash_node_base_5ed9::__Cr___upcast_bbb8a(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next_;
                }
            }
        }
        if (*Self::__Cr_size_d8a62(this)).wrapping_add(1) as f32 > bc as f32 * *Self::__Cr_max_load_factor_92f5b(this)
            || bc == 0
        {
            Self::__Cr___rehash_unique_usize_1ab68(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                    rt::f32_to_usize(__math_ceil_f32_c1fa4(
                        (*Self::__Cr_size_d8a62(this)).wrapping_add(1) as f32 / *Self::__Cr_max_load_factor_92f5b(this),
                    )),
                ),
            );
        }
        std::ptr::null_mut::<__hash_node_base_5ed9>()
    }
}

impl __hash_table_92c2 {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair_const_string_unique_ptr_Entry,
    ) -> *mut __hash_node_base_ff68 {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __Cr___constrain_hash_usize_usize_de357(__hash, bc);
            let mut ndptr = *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next_;
                while !ndptr.is_null()
                    && (__hash_node_base_ff68::__hash(ndptr) == __hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_ff68::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base_ff68::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_pair_const_string_unique_ptr_Entry_ref(
                            __hash_node_e83b::__get_value(__hash_node_base_ff68::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next_;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                    rt::f32_to_usize(__math_ceil_f32_c1fa4(
                        (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                    )),
                ),
            );
        }
        std::ptr::null_mut::<__hash_node_base_ff68>()
    }
}

impl __hash_table_29a1 {
    // Insert the node __nd into the container by pushing it into the right bucket,
    // and updating size(). Assumes that __nd->__hash is up-to-date, and that
    // rehashing has already occurred and that no element with the same key exists
    // in the map.
    pub unsafe fn __node_insert_unique_perform(this: *mut Self, __nd: *mut __hash_node_0dda) {
        let bc = Self::__Cr_bucket_count_const_d2b78(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base_5ed9::__Cr___hash_const_80503(__nd as *const __hash_node_base_5ed9),
            bc,
        );
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash);
        if pn.is_null() {
            pn = __hash_node_base_5ed9::__Cr___ptr_d2072(&raw mut (*this).__first_node_);
            (*__nd).base.__next_ = (*pn).__next_;
            (*pn).__next_ = __hash_node_base_5ed9::__Cr___ptr_d2072(__nd as *mut __hash_node_base_5ed9);
            // fix up __bucket_list_
            *unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash) = pn;
            if !(*__nd).base.__next_.is_null() {
                *unique_ptr_6821::__Cr_op_index_usize_const_58d34(
                    &raw const (*this).__bucket_list_,
                    __Cr___constrain_hash_usize_usize_de357(
                        __hash_node_base_5ed9::__Cr___hash_const_80503((*__nd).base.__next_),
                        bc,
                    ),
                ) = __hash_node_base_5ed9::__Cr___ptr_d2072(__nd as *mut __hash_node_base_5ed9);
            }
        } else {
            (*__nd).base.__next_ = (*pn).__next_;
            (*pn).__next_ = __hash_node_base_5ed9::__Cr___ptr_d2072(__nd as *mut __hash_node_base_5ed9);
        }
        let p_1 = Self::__Cr_size_d8a62(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl __hash_table_92c2 {
    pub unsafe fn __node_insert_unique_perform(this: *mut Self, __nd: *mut __hash_node_e83b) {
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base_ff68::__hash(__nd as *const __hash_node_base_ff68),
            bc,
        );
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash);
        if pn.is_null() {
            pn = __hash_node_base_ff68::__ptr(&raw mut (*this).__first_node_);
            (*__nd).base.__next_ = (*pn).__next_;
            (*pn).__next_ = __hash_node_base_ff68::__ptr(__nd as *mut __hash_node_base_ff68);
            // fix up __bucket_list_
            *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash) = pn;
            if !(*__nd).base.__next_.is_null() {
                *__Cr_unique_ptr_9516_a9516::op_index(
                    &raw const (*this).__bucket_list_,
                    __Cr___constrain_hash_usize_usize_de357(__hash_node_base_ff68::__hash((*__nd).base.__next_), bc),
                ) = __hash_node_base_ff68::__ptr(__nd as *mut __hash_node_base_ff68);
            }
        } else {
            (*__nd).base.__next_ = (*pn).__next_;
            (*pn).__next_ = __hash_node_base_ff68::__ptr(__nd as *mut __hash_node_base_ff68);
        }
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl __hash_table_29a1 {
    pub unsafe fn __node_insert_unique(this: *mut Self, __nd: *mut __hash_node_0dda) -> pair_35fc {
        (*__nd).__hash_ = (*Self::__Cr_hash_function_31900(this))
            .call_pair_const_string_bool_ref(__hash_node_0dda::__Cr___get_value_68337(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base_5ed9::__Cr___hash_const_80503(__nd as *const __hash_node_base_5ed9),
            __hash_node_0dda::__Cr___get_value_68337(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted: bool = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base_5ed9::__Cr___ptr_d2072(__nd as *mut __hash_node_base_5ed9);
            inserted = true;
        }
        pair_35fc::new_040d(__hash_iterator_8302::__Cr_new___hash_node_base_5ed9_ptr_d954e(existing_node), inserted)
    }
}

impl __hash_table_92c2 {
    pub unsafe fn __node_insert_unique(this: *mut Self, __nd: *mut __hash_node_e83b) -> pair_b786 {
        (*__nd).__hash_ = (*Self::hash_function(this))
            .call_pair_const_string_unique_ptr_Entry_ref(__hash_node_e83b::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base_ff68::__hash(__nd as *const __hash_node_base_ff68),
            __hash_node_e83b::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted: bool = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base_ff68::__ptr(__nd as *mut __hash_node_base_ff68);
            inserted = true;
        }
        pair_b786::new_e1bf(__hash_iterator_17f6::new(existing_node), inserted)
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_92d1 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_29a1 {
    pub unsafe fn __Cr___rehash_1_usize_1725_ca453(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_d2b78(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_d9b72(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_d8a62(this) as f32 / *Self::__Cr_max_load_factor_92f5b(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_d8a62(this) as f32 / *Self::__Cr_max_load_factor_92f5b(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_d9b72(this, __n);
            }
        }
    }
}

impl __hash_table_92c2 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr___rehash_1_usize_1725_265f5(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_26284(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_c6230(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_51a7e(this) as f32 / *Self::__Cr_max_load_factor_dfe58(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_51a7e(this) as f32 / *Self::__Cr_max_load_factor_dfe58(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_c6230(this, __n);
            }
        }
    }
}

impl __hash_table_b095 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_4677 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_02c7 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_InlineCacheState_18e2 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_OpIndex_a08c {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_NodeType_c645 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_1a75 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_1023 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_af58 =
            __bucket_list_deallocator_6710::__alloc(unique_ptr_2838::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_2838::reset_4f55(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_786e::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_a077>()
            },
        );
        *__bucket_list_deallocator_6710::size(unique_ptr_2838::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_a077>();
        }
        let mut pp = __hash_node_base_a077::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_a077::__hash(cp), __bucket_count);
        *unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_a077::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_92d1 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_887d =
            __bucket_list_deallocator_1228::__alloc(unique_ptr_ca1f::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_ca1f::reset_70b9(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_0a76::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_f664>()
            },
        );
        *__bucket_list_deallocator_1228::size(unique_ptr_ca1f::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_f664>();
        }
        let mut pp = __hash_node_base_f664::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f664::__hash(cp), __bucket_count);
        *unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f664::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_29a1 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_d9b72(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_aecf = __bucket_list_deallocator_a69a::__Cr___alloc_5f263(
            unique_ptr_6821::__Cr_get_deleter_7a528(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_6821::reset_acbc(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_c916::__Cr_allocate_allocator_aecf_ref_usize_a5c1a(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_5ed9>()
            },
        );
        *__bucket_list_deallocator_a69a::__Cr_size_a19d2(unique_ptr_6821::__Cr_get_deleter_7a528(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_5ed9>();
        }
        let mut pp = __hash_node_base_5ed9::__Cr___ptr_d2072(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5ed9::__Cr___hash_const_80503(cp), __bucket_count);
        *unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base_5ed9::__Cr___hash_const_80503(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_6821::__Cr_op_index_usize_const_58d34(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_92c2 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_7444 = __bucket_list_deallocator_b97f::__alloc(
            __Cr_unique_ptr_9516_a9516::get_deleter(&raw mut (*this).__bucket_list_),
        );
        __Cr_unique_ptr_9516_a9516::reset_b0c9(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_4c15::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_ff68>()
            },
        );
        *__bucket_list_deallocator_b97f::size(__Cr_unique_ptr_9516_a9516::get_deleter(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_ff68>();
        }
        let mut pp = __hash_node_base_ff68::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_ff68::__hash(cp), __bucket_count);
        *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_ff68::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_c6230(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_adf1 = __bucket_list_deallocator_b6cf::__Cr___alloc_1854a(
            unique_ptr_ff13::__Cr_get_deleter_4bbcf(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_ff13::reset_6e4f(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_7034::__Cr_allocate_allocator_adf1_ref_usize_b46ba(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_5e66>()
            },
        );
        *__bucket_list_deallocator_b6cf::__Cr_size_3ba80(unique_ptr_ff13::__Cr_get_deleter_4bbcf(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_5e66>();
        }
        let mut pp = __hash_node_base_5e66::__Cr___ptr_7338b(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5e66::__Cr___hash_const_f8c00(cp), __bucket_count);
        *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base_5e66::__Cr___hash_const_f8c00(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_b095 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_f83b =
            __bucket_list_deallocator_e942::__alloc(unique_ptr_294b::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_294b::reset_c298(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_23e3::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_1b82>()
            },
        );
        *__bucket_list_deallocator_e942::size(unique_ptr_294b::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_1b82>();
        }
        let mut pp = __hash_node_base_1b82::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1b82::__hash(cp), __bucket_count);
        *unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1b82::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_4677 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_1172 =
            __bucket_list_deallocator_9073::__alloc(unique_ptr_1310::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_1310::reset_2c58(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_d780::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_0efd>()
            },
        );
        *__bucket_list_deallocator_9073::size(unique_ptr_1310::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_0efd>();
        }
        let mut pp = __hash_node_base_0efd::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0efd::__hash(cp), __bucket_count);
        *unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0efd::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_02c7 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_9eac = __bucket_list_deallocator_dc50::__alloc(
            __Cr_unique_ptr_c280_fc280::get_deleter(&raw mut (*this).__bucket_list_),
        );
        __Cr_unique_ptr_c280_fc280::reset_66fe(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_d845::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_6bce>()
            },
        );
        *__bucket_list_deallocator_dc50::size(__Cr_unique_ptr_c280_fc280::get_deleter(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *__Cr_unique_ptr_c280_fc280::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_6bce>();
        }
        let mut pp = __hash_node_base_6bce::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_6bce::__hash(cp), __bucket_count);
        *__Cr_unique_ptr_c280_fc280::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_6bce::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*__Cr_unique_ptr_c280_fc280::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *__Cr_unique_ptr_c280_fc280::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**__Cr_unique_ptr_c280_fc280::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**__Cr_unique_ptr_c280_fc280::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_InlineCacheState_18e2 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_ddbe =
            __bucket_list_deallocator_20a0::__alloc(unique_ptr_0ab3::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_0ab3::reset_bb63(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_e1ac::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_5825>()
            },
        );
        *__bucket_list_deallocator_20a0::size(unique_ptr_0ab3::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_5825>();
        }
        let mut pp = __hash_node_base_5825::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5825::__hash(cp), __bucket_count);
        *unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5825::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_OpIndex_a08c {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_69e3 =
            __bucket_list_deallocator_e46d::__alloc(unique_ptr_e2f1::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_e2f1::reset_5f62(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_5c54::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr>()
            },
        );
        *__bucket_list_deallocator_e46d::size(unique_ptr_e2f1::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_e2f1::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base___hash_node_OpIndex_void_ptr_ptr>();
        }
        let mut pp = __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(cp),
            __bucket_count,
        );
        *unique_ptr_e2f1::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base___hash_node_OpIndex_void_ptr_ptr::__hash(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_e2f1::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_e2f1::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_e2f1::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_e2f1::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_NodeType_c645 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_f4dd =
            __bucket_list_deallocator_830e::__alloc(unique_ptr_37f9::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_37f9::reset_cd1e(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_4b7f::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_4205>()
            },
        );
        *__bucket_list_deallocator_830e::size(unique_ptr_37f9::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_37f9::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_4205>();
        }
        let mut pp = __hash_node_base_4205::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_4205::__hash(cp), __bucket_count);
        *unique_ptr_37f9::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_4205::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_37f9::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_37f9::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_37f9::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_37f9::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_1a75 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_951f =
            __bucket_list_deallocator_9dc0::__alloc(unique_ptr_fe27::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_fe27::reset_d78f(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_7c2d::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_b491>()
            },
        );
        *__bucket_list_deallocator_9dc0::size(unique_ptr_fe27::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_b491>();
        }
        let mut pp = __hash_node_base_b491::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash(cp), __bucket_count);
        *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_63ff =
            __bucket_list_deallocator_816f::__alloc(unique_ptr_1837::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_1837::reset_b4b0(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_0501::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_8d7a>()
            },
        );
        *__bucket_list_deallocator_816f::size(unique_ptr_1837::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_8d7a>();
        }
        let mut pp = __hash_node_base_8d7a::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash(cp), __bucket_count);
        *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_1023 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_02e1 =
            __bucket_list_deallocator_6a78::__alloc(unique_ptr_0e9e::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_0e9e::reset_7306(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_ae81::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_f396>()
            },
        );
        *__bucket_list_deallocator_6a78::size(unique_ptr_0e9e::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_0e9e::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_f396>();
        }
        let mut pp = __hash_node_base_f396::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f396::__hash(cp), __bucket_count);
        *unique_ptr_0e9e::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f396::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_0e9e::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_0e9e::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_0e9e::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_0e9e::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_92d1 {
    pub unsafe fn find_const_HeapEntry_ptr(this: *mut Self, __k: *const *const HeapEntry) -> __hash_iterator_83a0 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_ca1f::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_f664::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_f664::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_f664::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node_const_HeapEntry_ptr_void_ptr::__get_value(__hash_node_base_f664::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_83a0::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr_find_string_string_ref_1792_d00d6(this: *mut Self, __k: *const string) -> __hash_iterator_0631 {
        let bc = Self::__Cr_bucket_count_const_26284(this);
        if bc != 0 && *Self::__Cr_size_51a7e(this) != 0 {
            let hash: usize = (*Self::__Cr_hash_function_461d9(this)).__Cr_call_string_ref_const_eb9fa(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_ff13::__Cr_op_index_usize_const_b8653(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_5e66::__Cr___hash_const_f8c00(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base_5e66::__Cr___hash_const_f8c00(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_5e66::__Cr___hash_const_f8c00(nd) == hash
                        && (*Self::__Cr_key_eq_69d93(this))
                            .__Cr_call_pair_const_string_usize_ref_string_ref_const_2d07f(
                                __hash_node_5ff8::__Cr___get_value_901be(__hash_node_base_5e66::__Cr___upcast_e5722(
                                    nd,
                                )),
                                __k,
                            )
                    {
                        return __hash_iterator_0631::__Cr_new___hash_node_base_5e66_ptr_7761c(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::__Cr_end_dd58d(this)
    }
}

impl __hash_table_b095 {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_fa54 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_294b::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_1b82::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1b82::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_1b82::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_55b8::__get_value(__hash_node_base_1b82::__upcast(nd)), __k)
                    {
                        return __hash_iterator_fa54::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_4677 {
    pub unsafe fn find_usize(this: *mut Self, __k: *const usize) -> __hash_iterator_677f {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_1310::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_0efd::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0efd::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_0efd::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_3016::__get_value(__hash_node_base_0efd::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_677f::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator___hash_node_string_void_ptr_ptr {
        let bc = Self::__Cr_bucket_count_const_fdf37(this);
        if bc != 0 && *Self::__Cr_size_cc5b6(this) != 0 {
            let hash: usize =
                (*(Self::__Cr_hash_function_26b69(this) as *const __string_hash_i8_allocator_i8)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd) == hash
                        && (*Self::__Cr_key_eq_e71ea(this)).__Cr_call_string_ref_string_ref_const_d583a(
                            __hash_node_string_void_ptr::__Cr___get_value_06011(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_0c189(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_250cc(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_InlineCacheState_18e2 {
    pub unsafe fn find_InlineCacheState(this: *mut Self, __k: *const InlineCacheState) -> __hash_iterator_18ce {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*(Self::hash_function(this) as *const __hash_impl_InlineCacheState)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_5825::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5825::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_5825::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node_InlineCacheState_void_ptr::__get_value(__hash_node_base_5825::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_18ce::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_1a75 {
    pub unsafe fn find_MockJobHandle_ptr(
        this: *mut Self,
        __k: *const *mut MockPlatform_MockJobHandle,
    ) -> __hash_iterator_9625 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_b491::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_b491::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294::__get_value(
                                __hash_node_base_b491::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator_9625::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn find_MockJobHandle_ptr(
        this: *mut Self,
        __k: *const *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> __hash_iterator_2bb7 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_8d7a::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_8d7a::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d::__get_value(
                                __hash_node_base_8d7a::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator_2bb7::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    pub unsafe fn find_const_i8_ptr(this: *const Self, __k: *const *const i8) -> __hash_const_iterator_5ee0 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_2838::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_a077::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_a077::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_a077::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call(
                            *__hash_node_const_i8_ptr_void_ptr::__get_value(__hash_node_base_a077::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator_5ee0::new___hash_node_base_a077_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_1c7b {
    pub unsafe fn find_string_const(this: *const Self, __k: *const string) -> __hash_const_iterator_539c {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_c200::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_fafc::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_fafc::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(__hash_node_7495::__get_value(__hash_node_base_fafc::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator_539c::new___hash_node_base_fafc_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }
}

impl __hash_table_92c2 {
    pub unsafe fn find_string(this: *const Self, __k: *const string) -> __hash_const_iterator_84fe {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *__Cr_unique_ptr_9516_a9516::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_ff68::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_ff68::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_ff68::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(__hash_node_e83b::__get_value(__hash_node_base_ff68::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator_84fe::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }
}

impl __hash_table_InlineCacheState_18e2 {
    pub unsafe fn find_InlineCacheState_const(
        this: *const Self,
        __k: *const InlineCacheState,
    ) -> __hash_const_iterator_a657 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*(Self::hash_function_const(this) as *const __hash_impl_InlineCacheState)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_0ab3::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_5825::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5825::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_5825::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call(
                            *__hash_node_InlineCacheState_void_ptr::__get_value(__hash_node_base_5825::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator_a657::new___hash_node_base_5825_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }
}

impl __hash_table_29a1 {
    pub unsafe fn __construct_node_pair_i8_ptr_bool(this: *mut Self, __args: *mut pair_i8_ptr_bool) -> unique_ptr_1e5d {
        let na: *mut allocator_a10f = Self::__Cr___node_alloc_768f2(this);
        let mut h = unique_ptr_1e5d::new_1ab3(
            allocator_traits_342b::__Cr_allocate_allocator_a10f_ref_usize_84ff8(na, 1),
            __hash_node_destructor_7f58::__Cr_new_allocator_a10f_ref_bool_db5f0(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_9884(unique_ptr_1e5d::op_deref_aaac(&raw const h), 0, *na, __args);
        (*unique_ptr_1e5d::__Cr_get_deleter_3cd0b(&raw mut h)).__value_constructed = true;
        (*unique_ptr_1e5d::__Cr_op_arrow_const_78e0d(&raw const h)).__hash_ = (*Self::__Cr_hash_function_31900(this))
            .call_pair_const_string_bool_ref(__hash_node_0dda::__Cr___get_value_68337(
                unique_ptr_1e5d::__Cr_op_arrow_const_78e0d(&raw const h),
            ));
        ___h.forget();
        h
    }
}

impl __hash_table_92c2 {
    pub unsafe fn __construct_node_i8_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> unique_ptr_4317 {
        let na: *mut allocator_5354 = Self::__node_alloc(this);
        let mut h = unique_ptr_4317::new_05cb(
            allocator_traits_e350::allocate(na, 1),
            __hash_node_destructor_1c68::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_1680(unique_ptr_4317::op_deref_834a(&raw const h), 0, *na, *__args, __args_2);
        (*unique_ptr_4317::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_4317::op_arrow(&raw const h)).__hash_ = (*Self::hash_function(this))
            .call_pair_const_string_unique_ptr_Entry_ref(__hash_node_e83b::__get_value(unique_ptr_4317::op_arrow(
                &raw const h,
            )));
        ___h.forget();
        h
    }
}

impl __hash_table_const_i8_ptr_b7fa {
    pub unsafe fn __construct_node_hash_const_i8_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *mut *const i8,
    ) -> unique_ptr_bdc0 {
        let na: *mut allocator_3ee4 = Self::__node_alloc(this);
        let mut h = unique_ptr_bdc0::new_0974(
            allocator_traits_76c9::allocate(na, 1),
            __hash_node_destructor_cd6e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a6fd(unique_ptr_bdc0::op_deref_4173(&raw const h), __hash, *na, *__args);
        (*unique_ptr_bdc0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_92d1 {
    pub unsafe fn __construct_node_hash_const_HeapEntry_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *mut *const HeapEntry,
    ) -> unique_ptr_7e6d {
        let na: *mut allocator_c995 = Self::__node_alloc(this);
        let mut h = unique_ptr_7e6d::new_7068(
            allocator_traits_5448::allocate(na, 1),
            __hash_node_destructor_4144::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_58f2(unique_ptr_7e6d::op_deref_1b3c(&raw const h), __hash, *na, *__args);
        (*unique_ptr_7e6d::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_89cd {
    pub unsafe fn __Cr___construct_node_hash_pair_const_i32_i32_ref_usize_pair_const_i32_i32_ref_1855_214ba(
        this: *mut Self,
        __hash: usize,
        __args: *const pair_const_i32_i32,
    ) -> unique_ptr_b30e {
        let na: *mut allocator_9dfe = Self::__node_alloc(this);
        let mut h = unique_ptr_b30e::new_bb03(
            allocator_traits_12dc::allocate(na, 1),
            __hash_node_destructor_b15f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9b8e(unique_ptr_b30e::op_deref_e855(&raw const h), __hash, *na, *__args);
        (*unique_ptr_b30e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_hash_pair_i32_i32_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const pair_i32_i32,
    ) -> unique_ptr_b30e {
        let na: *mut allocator_9dfe = Self::__node_alloc(this);
        let mut h = unique_ptr_b30e::new_bb03(
            allocator_traits_12dc::allocate(na, 1),
            __hash_node_destructor_b15f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_16f1(unique_ptr_b30e::op_deref_e855(&raw const h), __hash, *na, *__args);
        (*unique_ptr_b30e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_hash_pair_const_i32_i32_ref_usize_pair_const_i32_i32_ref_1855_ee4e4(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_i32_i32,
    ) -> unique_ptr_b30e {
        let na: *mut allocator_9dfe = Self::__node_alloc(this);
        let mut h = unique_ptr_b30e::new_bb03(
            allocator_traits_12dc::allocate(na, 1),
            __hash_node_destructor_b15f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_93d7(unique_ptr_b30e::op_deref_e855(&raw const h), __hash, *na, *__args);
        (*unique_ptr_b30e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_hash_pair_const_i32_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_i32_i32,
    ) -> unique_ptr_b30e {
        let na: *mut allocator_9dfe = Self::__node_alloc(this);
        let mut h = unique_ptr_b30e::new_bb03(
            allocator_traits_12dc::allocate(na, 1),
            __hash_node_destructor_b15f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6f46(unique_ptr_b30e::op_deref_e855(&raw const h), __hash, *na, *__args);
        (*unique_ptr_b30e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_hash_pair_i32_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_i32_i32,
    ) -> unique_ptr_b30e {
        let na: *mut allocator_9dfe = Self::__node_alloc(this);
        let mut h = unique_ptr_b30e::new_bb03(
            allocator_traits_12dc::allocate(na, 1),
            __hash_node_destructor_b15f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1e20(unique_ptr_b30e::op_deref_e855(&raw const h), __hash, *na, *__args);
        (*unique_ptr_b30e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_efee {
    pub unsafe fn __construct_node_hash_3066(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_i32_ref_7cb02,
        __args_4: *mut tuple,
    ) -> unique_ptr_cc8b {
        let na: *mut allocator_ab4d = Self::__node_alloc(this);
        let mut h = unique_ptr_cc8b::new_6ab4(
            allocator_traits_e2ee::allocate(na, 1),
            __hash_node_destructor_2c17::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_3107(unique_ptr_cc8b::op_deref_70e8(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_cc8b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_1c7b {
    pub unsafe fn __construct_node_hash_pair_const_string_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_string_i32,
    ) -> unique_ptr_6316 {
        let na: *mut allocator_5c83 = Self::__node_alloc(this);
        let mut h = unique_ptr_6316::new_b45d(
            allocator_traits_2462::allocate(na, 1),
            __hash_node_destructor_9d67::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ba9d(unique_ptr_6316::op_deref_13e0(&raw const h), __hash, *na, __args);
        (*unique_ptr_6316::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_9907 {
    pub unsafe fn __construct_node_hash_string_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut string,
        __args_3: *mut usize,
    ) -> unique_ptr_297a {
        let na: *mut allocator_9476 = Self::__Cr___node_alloc_1d223(this);
        let mut h = unique_ptr_297a::new_dbbe(
            allocator_traits_77e5::__Cr_allocate_allocator_9476_ref_usize_5f4ea(na, 1),
            __hash_node_destructor_2beb::__Cr_new_allocator_9476_ref_bool_8803e(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e2c2(unique_ptr_297a::op_deref_90c9(&raw const h), __hash, *na, __args, __args_3);
        (*unique_ptr_297a::__Cr_get_deleter_88e53(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_b095 {
    pub unsafe fn __construct_node_hash_0733(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> __Cr_unique_ptr_4c80_24c80 {
        let na: *mut allocator_1011 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_4c80_24c80::new_4b81(
            allocator_traits_0f2d::allocate(na, 1),
            __hash_node_destructor_f69e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1a50(
            __Cr_unique_ptr_4c80_24c80::op_deref_aabc(&raw const h),
            __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*__Cr_unique_ptr_4c80_24c80::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_44bf {
    pub unsafe fn __construct_node_hash_bec2(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_u32_ref_e6c8d,
        __args_4: *mut tuple,
    ) -> unique_ptr_6590 {
        let na: *mut allocator_1217 = Self::__node_alloc(this);
        let mut h = unique_ptr_6590::new_dfb4(
            allocator_traits_fb7d::allocate(na, 1),
            __hash_node_destructor_82e5::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_51f5(unique_ptr_6590::op_deref_3433(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_6590::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_4677 {
    pub unsafe fn __construct_node_hash_pair_const_usize_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_usize_string,
    ) -> __Cr_unique_ptr_6409_76409 {
        let na: *mut allocator_9b15 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_6409_76409::new_0f02(
            allocator_traits_5f42::allocate(na, 1),
            __hash_node_destructor_329b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_f5d9(__Cr_unique_ptr_6409_76409::op_deref_9edf(&raw const h), __hash, *na, __args);
        (*__Cr_unique_ptr_6409_76409::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_02c7 {
    pub unsafe fn __construct_node_hash_f116(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_Type_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_b28d {
        let na: *mut allocator_ac17 = Self::__node_alloc(this);
        let mut h = unique_ptr_b28d::new_37ab(
            allocator_traits_4135::allocate(na, 1),
            __hash_node_destructor_812a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d426(unique_ptr_b28d::op_deref_bc3a(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_b28d::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_InlineCacheState_18e2 {
    pub unsafe fn __construct_node_hash_InlineCacheState_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const InlineCacheState,
    ) -> unique_ptr_750e {
        let na: *mut allocator_5241 = Self::__node_alloc(this);
        let mut h = unique_ptr_750e::new_3438(
            allocator_traits_395e::allocate(na, 1),
            __hash_node_destructor_f996::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d18b(unique_ptr_750e::op_deref_b719(&raw const h), __hash, *na, *__args);
        (*unique_ptr_750e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_OpIndex_a08c {
    pub unsafe fn __construct_node_hash_OpIndex_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const OpIndex,
    ) -> unique_ptr_9e86 {
        let na: *mut allocator___hash_node_OpIndex_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_9e86::new_d1a1(
            allocator_traits_9ce5::allocate(na, 1),
            __hash_node_destructor_235d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d184(unique_ptr_9e86::op_deref_f625(&raw const h), __hash, *na, *__args);
        (*unique_ptr_9e86::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_NodeType_c645 {
    pub unsafe fn __construct_node_hash_NodeType_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const NodeType,
    ) -> unique_ptr_d789 {
        let na: *mut allocator___hash_node_NodeType_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_d789::new_d9c9(
            allocator_traits_81fa::allocate(na, 1),
            __hash_node_destructor_7fbc::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_50cc(unique_ptr_d789::op_deref_fc46(&raw const h), __hash, *na, *__args);
        (*unique_ptr_d789::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_1a75 {
    pub unsafe fn __construct_node_hash_MockJobHandle_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *mut *mut MockPlatform_MockJobHandle,
    ) -> unique_ptr_3bde {
        let na: *mut allocator_e69c = Self::__node_alloc(this);
        let mut h = unique_ptr_3bde::new_b542(
            allocator_traits_8100::allocate(na, 1),
            __hash_node_destructor_18d9::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_14fe(unique_ptr_3bde::op_deref_4fc2(&raw const h), __hash, *na, *__args);
        (*unique_ptr_3bde::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn __construct_node_hash_MockJobHandle_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> __Cr_unique_ptr_8b0b_18b0b {
        let na: *mut allocator_bf54 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_8b0b_18b0b::new_cbea(
            allocator_traits_61b7::allocate(na, 1),
            __hash_node_destructor_a33e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b464(__Cr_unique_ptr_8b0b_18b0b::op_deref_2d76(&raw const h), __hash, *na, *__args);
        (*__Cr_unique_ptr_8b0b_18b0b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_1023 {
    pub unsafe fn __construct_node_hash_CanonicalTypeIndex_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const CanonicalTypeIndex,
    ) -> __Cr_unique_ptr_1f5f_81f5f {
        let na: *mut allocator_29d9 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_1f5f_81f5f::new_70e3(
            allocator_traits_85af::allocate(na, 1),
            __hash_node_destructor_8f46::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b049(__Cr_unique_ptr_1f5f_81f5f::op_deref_1d5e(&raw const h), __hash, *na, *__args);
        (*__Cr_unique_ptr_1f5f_81f5f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_1c7b {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_539c) -> __hash_iterator_d41a {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_539c_ref(__p, __hash_const_iterator_539c::new___hash_iterator_d41a_ref(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_d41a::new___hash_node_base_fafc_ptr(np);
        __hash_iterator_d41a::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_6316;
        r
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    ) -> __hash_iterator___hash_node_string_void_ptr_ptr {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(__p, __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_iterator___hash_node_string_void_ptr_ptr_a4696(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_250cc(np);
        __hash_iterator___hash_node_string_void_ptr_ptr::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_3daf;
        r
    }
}

impl __hash_table_1a75 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_348c) -> __hash_iterator_9625 {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_348c_ref(__p, __hash_const_iterator_348c::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_9625::new(np);
        __hash_iterator_9625::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_3bde;
        r
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_1e82) -> __hash_iterator_2bb7 {
        let np = __p.__node_;
        rt::check!(op_ne(__p, __hash_const_iterator_1e82::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_2bb7::new(np);
        __hash_iterator_2bb7::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut __Cr_unique_ptr_8b0b_18b0b;
        r
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __erase_unique_string(this: *mut Self, __k: *const string) -> usize {
        let i = Self::find_string(this, __k);
        if op_eq___hash_iterator___hash_node_string_void_ptr_ptr_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_iterator___hash_node_string_void_ptr_ptr_a4696(i));
        1
    }
}

impl __hash_table_1a75 {
    pub unsafe fn __erase_unique_MockJobHandle_ptr(
        this: *mut Self,
        __k: *const *mut MockPlatform_MockJobHandle,
    ) -> usize {
        let i = Self::find_MockJobHandle_ptr(this, __k);
        if op_eq___hash_iterator_9625_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_348c::new(i));
        1
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn __erase_unique_MockJobHandle_ptr(
        this: *mut Self,
        __k: *const *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    ) -> usize {
        let i = Self::find_MockJobHandle_ptr(this, __k);
        if op_eq___hash_iterator_2bb7_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_1e82::new(i));
        1
    }
}

impl __hash_table_1c7b {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_539c) -> unique_ptr_6316 {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_c200::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_fafc::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_c200::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_fafc>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_fafc::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_c200::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_fafc>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_6316::new_b45d(
            __hash_node_base_fafc::__upcast(cn),
            __hash_node_destructor_9d67::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn remove(
        this: *mut Self,
        __p: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    ) -> unique_ptr_3daf {
        // current node
        let cn = __p.__node_;
        let bc = Self::__Cr_bucket_count_const_fdf37(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(cn),
            bc,
        );
        // find previous node
        let mut pn = *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_ca114(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(pn),
                bc,
            ) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b((*cn).__next_),
                    bc,
                ) != chash
            {
                *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b((*cn).__next_),
                bc,
            );
            if nhash != chash {
                *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
        let p_1 = Self::__Cr_size_cc5b6(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_3daf::new_71e1(
            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_0c189(cn),
            __hash_node_destructor_3557::__Cr_new_allocator___hash_node_string_void_ptr_ref_bool_05df8(
                Self::__Cr___node_alloc_63fb2(this),
                true,
            ),
        )
    }
}

impl __hash_table_1a75 {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_348c) -> unique_ptr_3bde {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_b491::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_b491>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b491::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_fe27::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_b491>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_3bde::new_b542(
            __hash_node_base_b491::__upcast(cn),
            __hash_node_destructor_18d9::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_ccf1 {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_1e82) -> __Cr_unique_ptr_8b0b_18b0b {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_8d7a::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_8d7a>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8d7a::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_1837::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_8d7a>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        __Cr_unique_ptr_8b0b_18b0b::new_cbea(
            __hash_node_base_8d7a::__upcast(cn),
            __hash_node_destructor_a33e::new(Self::__node_alloc(this), true),
        )
    }
}
