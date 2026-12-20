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
use crate::lib::__functional::operations::equal_to_string;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_50bfb, __Cr___is_hash_power2_usize_9e0d9, __Cr___next_hash_pow2_usize_06013,
    __bucket_list_deallocator_0095, __bucket_list_deallocator_6f60, __bucket_list_deallocator_b6cf,
    __bucket_list_deallocator_fb24, __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_const_iterator_d6d5,
    __hash_iterator_0c20, __hash_iterator_3a45, __hash_iterator___hash_node_string_void_ptr_ptr, __hash_node_459f,
    __hash_node_5ff8, __hash_node_9506, __hash_node_base_5e66, __hash_node_base_9383,
    __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_base_db03, __hash_node_destructor_3557,
    __hash_node_destructor_73da, __hash_node_destructor_a84b, __hash_node_string_void_ptr, __hash_table_67aa,
    __hash_table_9907, __hash_table_c4d3, __hash_table_string_e946,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_15235;
use crate::lib::__memory::allocator::{
    allocator_0e5e, allocator_13de, allocator_2c4f, allocator_3095, allocator_9476,
    allocator___hash_node_string_void_ptr, allocator_a829, allocator_adf1,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_30de, allocator_traits_3d58, allocator_traits_5957, allocator_traits_7034, allocator_traits_70da,
    allocator_traits_77e5, allocator_traits_a8ed, allocator_traits_b7ad,
};
use crate::lib::__memory::pointer_traits::{
    pointer_traits_264a, pointer_traits_69d0, pointer_traits_abd4, pointer_traits_f678,
    pointer_traits_pair_const_string_usize_ptr,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_2c64, unique_ptr_3daf, unique_ptr_4f2c, unique_ptr_ab0b, unique_ptr_d3c8, unique_ptr_f517,
    unique_ptr_ff13,
};
use crate::lib::__utility::pair::{
    pair_737e, pair_9d8a, pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_e9ac,
    pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string};
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::lib::unordered_map::{
    __unordered_map_equal_string_4cc3, __unordered_map_equal_string_e87e, __unordered_map_equal_usize_b1d6,
    __unordered_map_hasher_string_3c4e, __unordered_map_hasher_string_aebe, __unordered_map_hasher_usize_4400,
};
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__functional::hash::{hash_Block_ptr, hash_const_ClassType_ptr, hash_const_Macro_ptr};
use crate::src::torque::copies::lib::__functional::operations::{
    equal_to_Block_ptr, equal_to_BuiltinPointerType, equal_to_UnionType, equal_to_const_ClassType_ptr,
    equal_to_const_Macro_ptr,
};
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_05f1, allocator_16e1, allocator_1d30, allocator_1edc, allocator_2df5, allocator_42b7, allocator_4602,
    allocator_4e65, allocator_5322, allocator_5d46, allocator_617b, allocator_6849, allocator_8ea8, allocator_9202,
    allocator_9344, allocator_9ae8, allocator___hash_node_Block_ptr_void_ptr, allocator___hash_node_UnionType_void_ptr,
    allocator_a10f, allocator_a2f3, allocator_a5f0, allocator_aeae, allocator_aecf, allocator_b5c4, allocator_c9cb,
    allocator_ca71, allocator_cab2, allocator_d05e, allocator_e4eb, allocator_e981, allocator_ed76, allocator_f0b0,
    allocator_f322, allocator_fa56, allocator_fc92, allocator_fe2a,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_06d9, allocator_traits_09db, allocator_traits_1cd9, allocator_traits_214a, allocator_traits_3276,
    allocator_traits_3326, allocator_traits_3401, allocator_traits_342b, allocator_traits_3448, allocator_traits_3bac,
    allocator_traits_446c, allocator_traits_4491, allocator_traits_46d2, allocator_traits_4d1f, allocator_traits_73ed,
    allocator_traits_8ed2, allocator_traits_941a, allocator_traits_9458, allocator_traits_a1c7, allocator_traits_c09b,
    allocator_traits_c460, allocator_traits_c849, allocator_traits_c916, allocator_traits_caf8, allocator_traits_cc9e,
    allocator_traits_cd13, allocator_traits_cdeb, allocator_traits_ceed, allocator_traits_dfb6, allocator_traits_e17f,
    allocator_traits_e229, allocator_traits_e50a, allocator_traits_ed8a, allocator_traits_f8bd, allocator_traits_fcf9,
    allocator_traits_ff93,
};
use crate::src::torque::copies::lib::__memory::construct_at::{
    __construct_at_096d, __construct_at_10e0, __construct_at_1754, __construct_at_1e5e, __construct_at_305c,
    __construct_at_3507, __construct_at_58c0, __construct_at_72a6, __construct_at_80b8, __construct_at_8e43,
    __construct_at_99a8, __construct_at_a23b, __construct_at_a2c0, __construct_at_ae3b, __construct_at_b1c7,
    __construct_at_b9cb, __construct_at_d757, __construct_at_d9c1, __construct_at_e317, __construct_at_ed4a,
    __construct_at_f0d1, __construct_at_fe62, __destroy_at_2a9c, __destroy_at_2c4c, __destroy_at_2d5b,
    __destroy_at_9570, __destroy_at___hash_node_UnionType_void_ptr, __destroy_at_b309, __destroy_at_cd75,
    __destroy_at_db93, __destroy_at_e3b5, __destroy_at_fae8,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __to_address_42b8, __to_address_6589, __to_address_74e2, __to_address_9021, __to_address_98ab,
    __to_address___hash_node_UnionType_void_ptr, __to_address_bc8e, __to_address_e4db, __to_address_e6c7,
    __to_address_f512, pointer_traits_03a8, pointer_traits_03db, pointer_traits_077e, pointer_traits_0a55,
    pointer_traits_0aa2, pointer_traits_0c7d, pointer_traits_1520, pointer_traits_201e, pointer_traits_4f2a,
    pointer_traits_56d1, pointer_traits_67b0, pointer_traits_6fd8, pointer_traits_8492, pointer_traits_9302,
    pointer_traits_94b0, pointer_traits_a269, pointer_traits_aff2, pointer_traits_b78c, pointer_traits_bb3c,
    pointer_traits_bd81, pointer_traits_bdb1, pointer_traits_ce0b, pointer_traits_d248, pointer_traits_d414,
    pointer_traits_f1a9, pointer_traits_pair_const_string_bool_ptr,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_0f00, unique_ptr_0fca, unique_ptr_19e2, unique_ptr_1e5d, unique_ptr_1e64, unique_ptr_2209,
    unique_ptr_2438, unique_ptr_2608, unique_ptr_297a, unique_ptr_2d5b, unique_ptr_3f40, unique_ptr_479e,
    unique_ptr_48ba, unique_ptr_5458, unique_ptr_6821, unique_ptr_6d15, unique_ptr_6e55, unique_ptr_7e8e,
    unique_ptr_8d79, unique_ptr_8f75, unique_ptr_91e8, unique_ptr_978a, unique_ptr_a298, unique_ptr_a39c,
    unique_ptr_a451, unique_ptr_a644, unique_ptr_b264, unique_ptr_b2ad, unique_ptr_c752, unique_ptr_c88e,
    unique_ptr_c8ee, unique_ptr_ccda, unique_ptr_cf93, unique_ptr_dba7, unique_ptr_e2be, unique_ptr_fa59,
};
use crate::src::torque::copies::lib::__utility::exchange::__exchange_usize_i32;
use crate::src::torque::copies::lib::__utility::pair::{
    __Cr_pair_const_Declarable_ptr_usize_3b261, __Cr_pair_const_Declarable_ptr_usize_df493,
    __Cr_pair_const_Field_ptr_usize_5a304, __Cr_pair_const_Field_ptr_usize_6cb85,
    __Cr_pair_const_Value_ptr_usize_4884e, __Cr_pair_const_Value_ptr_usize_c6b82, pair_00ca, pair_06fa, pair_0c4a,
    pair_0c65, pair_2054, pair_2246, pair_2f16, pair_35fc, pair_3795, pair_4b48, pair_594f, pair_7c13, pair_98b4,
    pair_Callable_ptr_usize, pair_a1ab, pair_a6d0, pair_b889, pair_const_Callable_ptr_usize, pair_const_Field_ptr_2a5b,
    pair_const_string_0af9, pair_const_string_5287, pair_const_string_b4f6, pair_const_string_bool, pair_d049,
    pair_d459, pair_d765, pair_d8d9, pair_e2c0, pair_f69b,
};
use crate::src::torque::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_3240a,
    __try_key_extraction_0ef1, __try_key_extraction_2b7d, __try_key_extraction_3d9c, __try_key_extraction_4541,
    __try_key_extraction_54e0, __try_key_extraction_5f61, __try_key_extraction_5f98,
    __try_key_extraction_Block_ptr_Lambda_c3ee, __try_key_extraction_Callable_ptr_3b07,
    __try_key_extraction_UnionType_Lambda_83d8, __try_key_extraction_const_Field_ptr_c478,
    __try_key_extraction_const_Macro_ptr_bd0a, __try_key_extraction_const_Value_ptr_cdd7, __try_key_extraction_e997,
    __try_key_extraction_string_Lambda_0b44, __try_key_extraction_string_Lambda_7a3a,
    __try_key_extraction_string_Lambda_98b8, __try_key_extraction_string_Lambda_c16c,
    __try_key_extraction_string_Lambda_c1ec, __try_key_extraction_string_Lambda_d1b2,
    __try_key_extraction_usize_Lambda_4b17,
};
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::copies::lib::tuple::{
    __Cr_tuple_Expression_ptr_ref_1ab56, __Cr_tuple_Expression_ptr_ref_be346, tuple_ClassType_ptr_ref,
    tuple_vector_const_Type_ptr_ref,
};
use crate::src::torque::copies::lib::unordered_map::{
    __unordered_map_equal_3836, __unordered_map_equal_5ded, __unordered_map_equal_Callable_ptr_b6aa,
    __unordered_map_equal_b715, __unordered_map_equal_bdea, __unordered_map_equal_const_Field_ptr_d8f8,
    __unordered_map_equal_const_Field_ptr_e234, __unordered_map_equal_const_Value_ptr_fff4, __unordered_map_equal_ea7d,
    __unordered_map_equal_string_0676, __unordered_map_equal_string_7c9c, __unordered_map_equal_string_7e8d,
    __unordered_map_equal_string_b90f, __unordered_map_hasher_12fa, __unordered_map_hasher_3f56,
    __unordered_map_hasher_70f9, __unordered_map_hasher_Callable_ptr_2295, __unordered_map_hasher_const_Field_ptr_1ba6,
    __unordered_map_hasher_const_Field_ptr_3a25, __unordered_map_hasher_const_Value_ptr_2b17,
    __unordered_map_hasher_de6b, __unordered_map_hasher_f8db, __unordered_map_hasher_string_1461,
    __unordered_map_hasher_string_1a24, __unordered_map_hasher_string_9f9b, __unordered_map_hasher_string_f69d,
};
use crate::src::torque::copies::src::base::hashing::{hash_BuiltinPointerType, hash_UnionType};
use crate::src::torque::declarable::{Callable, Declarable, Macro, Value};
use crate::src::torque::types::{BuiltinPointerType, ClassType, Field, UnionType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_e817 {
    pub __next_: *mut __hash_node_base_e817,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_6e6e {
    pub __next_: *mut __hash_node_base_6e6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_deba {
    pub __next_: *mut __hash_node_base_deba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_afdb {
    pub __next_: *mut __hash_node_base_afdb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_3f9f {
    pub __next_: *mut __hash_node_base_3f9f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_d0b8 {
    pub __next_: *mut __hash_node_base_d0b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_92e5 {
    pub __next_: *mut __hash_node_base_92e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_8b6f {
    pub __next_: *mut __hash_node_base_8b6f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_5ed9 {
    pub __next_: *mut __hash_node_base_5ed9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_0385 {
    pub __next_: *mut __hash_node_base_0385,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_57c6 {
    pub __next_: *mut __hash_node_base_57c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_1db0 {
    pub __next_: *mut __hash_node_base_1db0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_b6af {
    pub __next_: *mut __hash_node_base_b6af,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_c57a {
    pub __next_: *mut __hash_node_base_c57a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_f157 {
    pub __next_: *mut __hash_node_base_f157,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_9947 {
    pub __next_: *mut __hash_node_base_9947,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_889a {
    pub __next_: *mut __hash_node_base_889a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_d60a {
    pub __next_: *mut __hash_node_base_d60a,
}

impl __hash_node_base_e817 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_1520::pointer_to(this) }
}

impl __hash_node_base_6e6e {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_bdb1::pointer_to(this) }
}

impl __hash_node_base_deba {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_0c7d::pointer_to(this) }
}

impl __hash_node_base_afdb {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_67b0::pointer_to(this) }
}

impl __hash_node_base_3f9f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_b78c::pointer_to(this) }
}

impl __hash_node_base_92e5 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_6fd8::pointer_to(this) }
}

impl __hash_node_base_8b6f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_9302::pointer_to(this) }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr___ptr_faef9(this: *mut Self) -> *mut Self {
        pointer_traits_d414::__Cr_pointer_to___hash_node_base_5ed9_ref_37eb2(this)
    }
}

impl __hash_node_base_0385 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_03a8::pointer_to(this) }
}

impl __hash_node_base_57c6 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_56d1::pointer_to(this) }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr___ptr_19bb7(this: *mut Self) -> *mut Self {
        pointer_traits_264a::__Cr_pointer_to___hash_node_base_db03_ref_665cf(this)
    }
}

impl __hash_node_base_1db0 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_077e::pointer_to(this) }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr___ptr_f90b4(this: *mut Self) -> *mut Self {
        pointer_traits_69d0::__Cr_pointer_to___hash_node_base_5e66_ref_8cfd9(this)
    }
}

impl __hash_node_base_b6af {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_bb3c::pointer_to(this) }
}

impl __hash_node_base_c57a {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_ce0b::pointer_to(this) }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr___ptr_60050(this: *mut Self) -> *mut Self {
        pointer_traits_abd4::__Cr_pointer_to___hash_node_base_9383_ref_b80be(this)
    }
}

impl __hash_node_base_f157 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_aff2::pointer_to(this) }
}

impl __hash_node_base___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr___ptr_7467e(this: *mut Self) -> *mut Self {
        pointer_traits_f678::__Cr_pointer_to___hash_node_base___hash_node_string_void_ptr_pt_8bfd2(this)
    }
}

impl __hash_node_base_9947 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_0aa2::pointer_to(this) }
}

impl __hash_node_base_889a {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_a269::pointer_to(this) }
}

impl __hash_node_base_d60a {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_8492::pointer_to(this) }
}

impl __hash_node_base_e817 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
        pointer_traits_1520::pointer_to(this) as *mut __hash_node_const_ClassType_ptr_void_ptr
    }
}

impl __hash_node_base_6e6e {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_const_Macro_ptr_void_ptr {
        pointer_traits_bdb1::pointer_to(this) as *mut __hash_node_const_Macro_ptr_void_ptr
    }
}

impl __hash_node_base_deba {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_2dd3 {
        pointer_traits_0c7d::pointer_to(this) as *mut __hash_node_2dd3
    }
}

impl __hash_node_base_afdb {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_3120 {
        pointer_traits_67b0::pointer_to(this) as *mut __hash_node_3120
    }
}

impl __hash_node_base_3f9f {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_f7c6 {
        pointer_traits_b78c::pointer_to(this) as *mut __hash_node_f7c6
    }
}

impl __hash_node_base_d0b8 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_ed6e {
        pointer_traits_94b0::pointer_to(this) as *mut __hash_node_ed6e
    }
}

impl __hash_node_base_92e5 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_0053 {
        pointer_traits_6fd8::pointer_to(this) as *mut __hash_node_0053
    }
}

impl __hash_node_base_8b6f {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_0f90 {
        pointer_traits_9302::pointer_to(this) as *mut __hash_node_0f90
    }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr___upcast_ddc68(this: *mut Self) -> *mut __hash_node_0dda {
        pointer_traits_d414::__Cr_pointer_to___hash_node_base_5ed9_ref_37eb2(this) as *mut __hash_node_0dda
    }
}

impl __hash_node_base_0385 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_8859 {
        pointer_traits_03a8::pointer_to(this) as *mut __hash_node_8859
    }
}

impl __hash_node_base_57c6 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_8139 {
        pointer_traits_56d1::pointer_to(this) as *mut __hash_node_8139
    }
}

impl __hash_node_base_1db0 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_d4ca {
        pointer_traits_077e::pointer_to(this) as *mut __hash_node_d4ca
    }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr___upcast_8afe1(this: *mut Self) -> *mut __hash_node_5ff8 {
        pointer_traits_69d0::__Cr_pointer_to___hash_node_base_5e66_ref_8cfd9(this) as *mut __hash_node_5ff8
    }
}

impl __hash_node_base_b6af {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_57fd {
        pointer_traits_bb3c::pointer_to(this) as *mut __hash_node_57fd
    }
}

impl __hash_node_base_c57a {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_0906 {
        pointer_traits_ce0b::pointer_to(this) as *mut __hash_node_0906
    }
}

impl __hash_node_base_f157 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_30c1 {
        pointer_traits_aff2::pointer_to(this) as *mut __hash_node_30c1
    }
}

impl __hash_node_base_9947 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_Block_ptr_void_ptr {
        pointer_traits_0aa2::pointer_to(this) as *mut __hash_node_Block_ptr_void_ptr
    }
}

impl __hash_node_base_889a {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_BuiltinPointerType_void_ptr {
        pointer_traits_a269::pointer_to(this) as *mut __hash_node_BuiltinPointerType_void_ptr
    }
}

impl __hash_node_base_d60a {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_UnionType_void_ptr {
        pointer_traits_8492::pointer_to(this) as *mut __hash_node_UnionType_void_ptr
    }
}

impl __hash_node_base_e817 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_const_ClassType_ptr_void_ptr)).__hash_
    }
}

impl __hash_node_base_6e6e {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_const_Macro_ptr_void_ptr)).__hash_
    }
}

impl __hash_node_base_deba {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_2dd3)).__hash_ }
}

impl __hash_node_base_afdb {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_3120)).__hash_ }
}

impl __hash_node_base_3f9f {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_f7c6)).__hash_ }
}

impl __hash_node_base_92e5 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_0053)).__hash_ }
}

impl __hash_node_base_8b6f {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_0f90)).__hash_ }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr___hash_const_5c0fb(this: *const Self) -> usize { (*(this as *const __hash_node_0dda)).__hash_ }
}

impl __hash_node_base_0385 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_8859)).__hash_ }
}

impl __hash_node_base_57c6 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_8139)).__hash_ }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr___hash_const_efe50(this: *const Self) -> usize { (*(this as *const __hash_node_459f)).__hash_ }
}

impl __hash_node_base_1db0 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_d4ca)).__hash_ }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr___hash_const_720d1(this: *const Self) -> usize { (*(this as *const __hash_node_5ff8)).__hash_ }
}

impl __hash_node_base_b6af {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_57fd)).__hash_ }
}

impl __hash_node_base_c57a {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_0906)).__hash_ }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr___hash_const_994b3(this: *const Self) -> usize { (*(this as *const __hash_node_9506)).__hash_ }
}

impl __hash_node_base_f157 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_30c1)).__hash_ }
}

impl __hash_node_base___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr___hash_const_919ef(this: *const Self) -> usize {
        (*(this as *const __hash_node_string_void_ptr)).__hash_
    }
}

impl __hash_node_base_9947 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_Block_ptr_void_ptr)).__hash_ }
}

impl __hash_node_base_889a {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_BuiltinPointerType_void_ptr)).__hash_
    }
}

impl __hash_node_base_d60a {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_UnionType_void_ptr)).__hash_ }
}

impl __hash_node_base_e817 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_6e6e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_deba {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_afdb {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_3f9f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_d0b8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_92e5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_8b6f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr_new_21423() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_0385 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_57c6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr_new_05dd2() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_1db0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr_new_659a3() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_b6af {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_c57a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr_new_603ec() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_f157 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_830b5() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_9947 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_889a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_d60a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_e817 {
    #[inline]
    pub unsafe fn new___hash_node_base_e817_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_6e6e {
    #[inline]
    pub unsafe fn new___hash_node_base_6e6e_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_deba {
    #[inline]
    pub unsafe fn new___hash_node_base_deba_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_afdb {
    #[inline]
    pub unsafe fn new___hash_node_base_afdb_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_3f9f {
    #[inline]
    pub unsafe fn new___hash_node_base_3f9f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_92e5 {
    #[inline]
    pub unsafe fn new___hash_node_base_92e5_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_8b6f {
    #[inline]
    pub unsafe fn new___hash_node_base_8b6f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_5ed9 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5ed9_ptr_a3128(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_0385 {
    #[inline]
    pub unsafe fn new___hash_node_base_0385_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_57c6 {
    #[inline]
    pub unsafe fn new___hash_node_base_57c6_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_db03_ptr_c9300(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_1db0 {
    #[inline]
    pub unsafe fn new___hash_node_base_1db0_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5e66_ptr_27ecb(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_b6af {
    #[inline]
    pub unsafe fn new___hash_node_base_b6af_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_c57a {
    #[inline]
    pub unsafe fn new___hash_node_base_c57a_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_9383_ptr_a4663(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_f157 {
    #[inline]
    pub unsafe fn new___hash_node_base_f157_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base___hash_node_string_void_ptr_pt_6d4f4(__next: *mut Self) -> Self {
        Self { __next_: __next }
    }
}

impl __hash_node_base_9947 {
    #[inline]
    pub unsafe fn new___hash_node_base_9947_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_889a {
    #[inline]
    pub unsafe fn new___hash_node_base_889a_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_d60a {
    #[inline]
    pub unsafe fn new___hash_node_base_d60a_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_const_ClassType_ptr_void_ptr {
    pub base: __hash_node_base_e817,
    pub __hash_: usize,
    pub __value_: *const ClassType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_const_Macro_ptr_void_ptr {
    pub base: __hash_node_base_6e6e,
    pub __hash_: usize,
    pub __value_: *const Macro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_2dd3 {
    pub base: __hash_node_base_deba,
    pub __hash_: usize,
    pub __value_: pair_0c4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_3120 {
    pub base: __hash_node_base_afdb,
    pub __hash_: usize,
    pub __value_: __Cr_pair_const_Declarable_ptr_usize_3b261,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_f7c6 {
    pub base: __hash_node_base_3f9f,
    pub __hash_: usize,
    pub __value_: pair_a1ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_ed6e {
    pub base: __hash_node_base_d0b8,
    pub __hash_: usize,
    pub __value_: pair_const_Field_ptr_2a5b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_0053 {
    pub base: __hash_node_base_92e5,
    pub __hash_: usize,
    pub __value_: __Cr_pair_const_Field_ptr_usize_6cb85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_0f90 {
    pub base: __hash_node_base_8b6f,
    pub __hash_: usize,
    pub __value_: __Cr_pair_const_Value_ptr_usize_c6b82,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_0dda {
    pub base: __hash_node_base_5ed9,
    pub __hash_: usize,
    pub __value_: pair_const_string_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_8859 {
    pub base: __hash_node_base_0385,
    pub __hash_: usize,
    pub __value_: pair_const_string_5287,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_8139 {
    pub base: __hash_node_base_57c6,
    pub __hash_: usize,
    pub __value_: pair_const_string_0af9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_d4ca {
    pub base: __hash_node_base_1db0,
    pub __hash_: usize,
    pub __value_: pair_const_string_b4f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_57fd {
    pub base: __hash_node_base_b6af,
    pub __hash_: usize,
    pub __value_: pair_b889,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_0906 {
    pub base: __hash_node_base_c57a,
    pub __hash_: usize,
    pub __value_: pair_f69b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_30c1 {
    pub base: __hash_node_base_f157,
    pub __hash_: usize,
    pub __value_: pair_const_Callable_ptr_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_Block_ptr_void_ptr {
    pub base: __hash_node_base_9947,
    pub __hash_: usize,
    pub __value_: *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_BuiltinPointerType_void_ptr {
    pub base: __hash_node_base_889a,
    pub __hash_: usize,
    pub __value_: BuiltinPointerType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_UnionType_void_ptr {
    pub base: __hash_node_base_d60a,
    pub __hash_: usize,
    pub __value_: UnionType,
}

impl __hash_node_const_ClassType_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const ClassType { &raw mut (*this).__value_ }
}

impl __hash_node_const_Macro_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const Macro { &raw mut (*this).__value_ }
}

impl __hash_node_2dd3 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_0c4a { &raw mut (*this).__value_ }
}

impl __hash_node_3120 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_Declarable_ptr_usize_3b261 {
        &raw mut (*this).__value_
    }
}

impl __hash_node_f7c6 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_a1ab { &raw mut (*this).__value_ }
}

impl __hash_node_ed6e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_Field_ptr_2a5b { &raw mut (*this).__value_ }
}

impl __hash_node_0053 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_Field_ptr_usize_6cb85 {
        &raw mut (*this).__value_
    }
}

impl __hash_node_0f90 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_Value_ptr_usize_c6b82 {
        &raw mut (*this).__value_
    }
}

impl __hash_node_0dda {
    #[inline]
    pub unsafe fn __Cr___get_value_d6bb3(this: *mut Self) -> *mut pair_const_string_bool { &raw mut (*this).__value_ }
}

impl __hash_node_8859 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_5287 { &raw mut (*this).__value_ }
}

impl __hash_node_8139 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_0af9 { &raw mut (*this).__value_ }
}

impl __hash_node_d4ca {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_b4f6 { &raw mut (*this).__value_ }
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn __Cr___get_value_9f38e(this: *mut Self) -> *mut pair_const_string_usize { &raw mut (*this).__value_ }
}

impl __hash_node_57fd {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_b889 { &raw mut (*this).__value_ }
}

impl __hash_node_0906 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_f69b { &raw mut (*this).__value_ }
}

impl __hash_node_9506 {
    #[inline]
    pub unsafe fn __Cr___get_value_cd274(this: *mut Self) -> *mut pair_const_usize_usize { &raw mut (*this).__value_ }
}

impl __hash_node_30c1 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_Callable_ptr_usize { &raw mut (*this).__value_ }
}

impl __hash_node_Block_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut Block { &raw mut (*this).__value_ }
}

impl __hash_node_BuiltinPointerType_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut BuiltinPointerType { &raw mut (*this).__value_ }
}

impl __hash_node_UnionType_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut UnionType { &raw mut (*this).__value_ }
}

impl __hash_node_const_ClassType_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_414d(this: *mut Self, __hash: usize, __na: allocator_5322, __args: *const ClassType) {
        *(this as *mut __hash_node_base_e817) =
            __hash_node_base_e817::new___hash_node_base_e817_ptr(std::ptr::null_mut::<__hash_node_base_e817>());
        (*this).__hash_ = __hash;
        allocator_traits_46d2::construct_da3a(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_const_Macro_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_446d(this: *mut Self, __hash: usize, __na: allocator_aeae, __args: *const Macro) {
        *(this as *mut __hash_node_base_6e6e) =
            __hash_node_base_6e6e::new___hash_node_base_6e6e_ptr(std::ptr::null_mut::<__hash_node_base_6e6e>());
        (*this).__hash_ = __hash;
        allocator_traits_e50a::construct_const_Macro_ptr_Macro_ptr_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_2dd3 {
    #[inline]
    pub unsafe fn ctor_f636(
        this: *mut Self,
        __hash: usize,
        __na: allocator_fa56,
        __args: piecewise_construct_t,
        __args_4: tuple_ClassType_ptr_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_deba) =
            __hash_node_base_deba::new___hash_node_base_deba_ptr(std::ptr::null_mut::<__hash_node_base_deba>());
        (*this).__hash_ = __hash;
        allocator_traits_fcf9::construct_9696(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_3120 {
    #[inline]
    pub unsafe fn ctor_faae(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9ae8,
        __args: __Cr_pair_const_Declarable_ptr_usize_df493,
    ) {
        *(this as *mut __hash_node_base_afdb) =
            __hash_node_base_afdb::new___hash_node_base_afdb_ptr(std::ptr::null_mut::<__hash_node_base_afdb>());
        (*this).__hash_ = __hash;
        allocator_traits_4491::construct_4cae(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_f7c6 {
    #[inline]
    pub unsafe fn ctor_ad50(
        this: *mut Self,
        __hash: usize,
        __na: allocator_5d46,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_Expression_ptr_ref_1ab56,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_3f9f) =
            __hash_node_base_3f9f::new___hash_node_base_3f9f_ptr(std::ptr::null_mut::<__hash_node_base_3f9f>());
        (*this).__hash_ = __hash;
        allocator_traits_73ed::construct_3741(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn ctor_a2f2(
        this: *mut Self,
        __hash: usize,
        __na: allocator_5d46,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_Expression_ptr_ref_be346,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_3f9f) =
            __hash_node_base_3f9f::new___hash_node_base_3f9f_ptr(std::ptr::null_mut::<__hash_node_base_3f9f>());
        (*this).__hash_ = __hash;
        allocator_traits_73ed::construct_c14d(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_0053 {
    #[inline]
    pub unsafe fn ctor_e852(
        this: *mut Self,
        __hash: usize,
        __na: allocator_4e65,
        __args: __Cr_pair_const_Field_ptr_usize_5a304,
    ) {
        *(this as *mut __hash_node_base_92e5) =
            __hash_node_base_92e5::new___hash_node_base_92e5_ptr(std::ptr::null_mut::<__hash_node_base_92e5>());
        (*this).__hash_ = __hash;
        allocator_traits_f8bd::construct_2612(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_0f90 {
    #[inline]
    pub unsafe fn ctor_5364(
        this: *mut Self,
        __hash: usize,
        __na: allocator_a5f0,
        __args: __Cr_pair_const_Value_ptr_usize_4884e,
    ) {
        *(this as *mut __hash_node_base_8b6f) =
            __hash_node_base_8b6f::new___hash_node_base_8b6f_ptr(std::ptr::null_mut::<__hash_node_base_8b6f>());
        (*this).__hash_ = __hash;
        allocator_traits_1cd9::construct_c997(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_0dda {
    #[inline]
    pub unsafe fn ctor_dfaa(
        this: *mut Self,
        __hash: usize,
        __na: allocator_a10f,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_5ed9) = __hash_node_base_5ed9::__Cr_new___hash_node_base_5ed9_ptr_a3128(
            std::ptr::null_mut::<__hash_node_base_5ed9>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_342b::construct_d6af(__na, Self::__Cr___get_value_d6bb3(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_8859 {
    #[inline]
    pub unsafe fn ctor_1119(
        this: *mut Self,
        __hash: usize,
        __na: allocator_617b,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_0385) =
            __hash_node_base_0385::new___hash_node_base_0385_ptr(std::ptr::null_mut::<__hash_node_base_0385>());
        (*this).__hash_ = __hash;
        allocator_traits_06d9::construct_f497(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_8139 {
    #[inline]
    pub unsafe fn ctor_ec95(
        this: *mut Self,
        __hash: usize,
        __na: allocator_e4eb,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_57c6) =
            __hash_node_base_57c6::new___hash_node_base_57c6_ptr(std::ptr::null_mut::<__hash_node_base_57c6>());
        (*this).__hash_ = __hash;
        allocator_traits_3401::construct_d0cc(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn ctor_2b40(
        this: *mut Self,
        __hash: usize,
        __na: allocator_0e5e,
        __args: *const pair_const_string_string,
    ) {
        *(this as *mut __hash_node_base_db03) = __hash_node_base_db03::__Cr_new___hash_node_base_db03_ptr_c9300(
            std::ptr::null_mut::<__hash_node_base_db03>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_b7ad::construct_7a34(__na, Self::__Cr___get_value_fb96a(this), __args);
    }
}

impl __hash_node_d4ca {
    #[inline]
    pub unsafe fn ctor_e0a7(
        this: *mut Self,
        __hash: usize,
        __na: allocator_d05e,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_1db0) =
            __hash_node_base_1db0::new___hash_node_base_1db0_ptr(std::ptr::null_mut::<__hash_node_base_1db0>());
        (*this).__hash_ = __hash;
        allocator_traits_cdeb::construct_da85(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn ctor_45ff(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9476,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_5e66) = __hash_node_base_5e66::__Cr_new___hash_node_base_5e66_ptr_27ecb(
            std::ptr::null_mut::<__hash_node_base_5e66>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_77e5::construct_8593(__na, Self::__Cr___get_value_9f38e(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_57fd {
    #[inline]
    pub unsafe fn ctor_cfd2(
        this: *mut Self,
        __hash: usize,
        __na: allocator_cab2,
        __args: piecewise_construct_t,
        __args_4: tuple_vector_const_Type_ptr_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_b6af) =
            __hash_node_base_b6af::new___hash_node_base_b6af_ptr(std::ptr::null_mut::<__hash_node_base_b6af>());
        (*this).__hash_ = __hash;
        allocator_traits_c460::construct_a594(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_0906 {
    #[inline]
    pub unsafe fn ctor_cfb4(
        this: *mut Self,
        __hash: usize,
        __na: allocator_4602,
        __args: piecewise_construct_t,
        __args_4: tuple_vector_const_Type_ptr_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_c57a) =
            __hash_node_base_c57a::new___hash_node_base_c57a_ptr(std::ptr::null_mut::<__hash_node_base_c57a>());
        (*this).__hash_ = __hash;
        allocator_traits_941a::construct_9648(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_9506 {
    #[inline]
    pub unsafe fn ctor_8801(this: *mut Self, __hash: usize, __na: allocator_13de, __args: pair_usize_usize) {
        *(this as *mut __hash_node_base_9383) = __hash_node_base_9383::__Cr_new___hash_node_base_9383_ptr_a4663(
            std::ptr::null_mut::<__hash_node_base_9383>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_70da::construct_a67f(__na, Self::__Cr___get_value_cd274(this), __args);
    }
}

impl __hash_node_30c1 {
    #[inline]
    pub unsafe fn ctor_ffc9(this: *mut Self, __hash: usize, __na: allocator_9344, __args: pair_Callable_ptr_usize) {
        *(this as *mut __hash_node_base_f157) =
            __hash_node_base_f157::new___hash_node_base_f157_ptr(std::ptr::null_mut::<__hash_node_base_f157>());
        (*this).__hash_ = __hash;
        allocator_traits_ceed::construct_d852(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_3b70(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_string_void_ptr,
        __args: *const string,
    ) {
        *(this as *mut __hash_node_base___hash_node_string_void_ptr_ptr) = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_6d4f4(std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>());
        (*this).__hash_ = __hash;
        allocator_traits_5957::__Cr_construct_string_string_ref_0_allocator___hash_node_string_void_ptr_ref_strin_385d0(
            __na,
            Self::__Cr___get_value_0152b(this),
            __args,
        );
    }
}

impl __hash_node_Block_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_f1ea(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_Block_ptr_void_ptr,
        __args: *mut Block,
    ) {
        *(this as *mut __hash_node_base_9947) =
            __hash_node_base_9947::new___hash_node_base_9947_ptr(std::ptr::null_mut::<__hash_node_base_9947>());
        (*this).__hash_ = __hash;
        allocator_traits_8ed2::construct_Block_ptr_Block_ptr_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_BuiltinPointerType_void_ptr {
    #[inline]
    pub unsafe fn ctor_1585(this: *mut Self, __hash: usize, __na: allocator_9202, __args: *mut BuiltinPointerType) {
        *(this as *mut __hash_node_base_889a) =
            __hash_node_base_889a::new___hash_node_base_889a_ptr(std::ptr::null_mut::<__hash_node_base_889a>());
        (*this).__hash_ = __hash;
        allocator_traits_cd13::construct_e3fd(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_UnionType_void_ptr {
    #[inline]
    pub unsafe fn ctor_3945(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_UnionType_void_ptr,
        __args: *mut UnionType,
    ) {
        *(this as *mut __hash_node_base_d60a) =
            __hash_node_base_d60a::new___hash_node_base_d60a_ptr(std::ptr::null_mut::<__hash_node_base_d60a>());
        (*this).__hash_ = __hash;
        allocator_traits_3276::construct_UnionType_UnionType_0(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_ed6e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_0dda {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_8859 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_8139 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_d4ca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn __Cr_dtor_328aa(this: *mut Self) {}
}

impl __hash_node_57fd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_0906 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_BuiltinPointerType_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_UnionType_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_b6d1 {
    pub __node_: *mut __hash_node_base_e817,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_ee00 {
    pub __node_: *mut __hash_node_base_6e6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_0522 {
    pub __node_: *mut __hash_node_base_deba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_7c45 {
    pub __node_: *mut __hash_node_base_afdb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_5131 {
    pub __node_: *mut __hash_node_base_3f9f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_e2d2 {
    pub __node_: *mut __hash_node_base_92e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_6f78 {
    pub __node_: *mut __hash_node_base_8b6f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_8302 {
    pub __node_: *mut __hash_node_base_5ed9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_3747 {
    pub __node_: *mut __hash_node_base_0385,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_d432 {
    pub __node_: *mut __hash_node_base_57c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_8e6d {
    pub __node_: *mut __hash_node_base_1db0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_0631 {
    pub __node_: *mut __hash_node_base_5e66,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_fd2b {
    pub __node_: *mut __hash_node_base_b6af,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_315b {
    pub __node_: *mut __hash_node_base_c57a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_95b4 {
    pub __node_: *mut __hash_node_base_f157,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_c822 {
    pub __node_: *mut __hash_node_base_9947,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_ffa9 {
    pub __node_: *mut __hash_node_base_889a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_0065 {
    pub __node_: *mut __hash_node_base_d60a,
}

impl __hash_iterator_7c45 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_const_Declarable_ptr_usize_3b261 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_3120::__get_value(__hash_node_base_afdb::__upcast(self.__node_))
    }
}

impl __hash_iterator_e2d2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_const_Field_ptr_usize_6cb85 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_0053::__get_value(__hash_node_base_92e5::__upcast(self.__node_))
    }
}

impl __hash_iterator_6f78 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_const_Value_ptr_usize_c6b82 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_0f90::__get_value(__hash_node_base_8b6f::__upcast(self.__node_))
    }
}

impl __hash_iterator_8302 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_bool {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_0dda::__Cr___get_value_d6bb3(__hash_node_base_5ed9::__Cr___upcast_ddc68(self.__node_))
    }
}

impl __hash_iterator_0631 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_c7424(self) -> *mut pair_const_string_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_5ff8::__Cr___get_value_9f38e(__hash_node_base_5e66::__Cr___upcast_8afe1(self.__node_))
    }
}

impl __hash_iterator_3a45 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_d1482(self) -> *mut pair_const_usize_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_9506::__Cr___get_value_cd274(__hash_node_base_9383::__Cr___upcast_3763e(self.__node_))
    }
}

impl __hash_iterator_95b4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_Callable_ptr_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_30c1::__get_value(__hash_node_base_f157::__upcast(self.__node_))
    }
}

impl __hash_iterator_0522 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_0c4a {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_d248::pointer_to(__hash_node_2dd3::__get_value(__hash_node_base_deba::__upcast(self.__node_)))
    }
}

impl __hash_iterator_5131 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_a1ab {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_bd81::pointer_to(__hash_node_f7c6::__get_value(__hash_node_base_3f9f::__upcast(self.__node_)))
    }
}

impl __hash_iterator_8302 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_bool {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_string_bool_ptr::pointer_to(__hash_node_0dda::__Cr___get_value_d6bb3(
            __hash_node_base_5ed9::__Cr___upcast_ddc68(self.__node_),
        ))
    }
}

impl __hash_iterator_3747 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_5287 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_0a55::pointer_to(__hash_node_8859::__get_value(__hash_node_base_0385::__upcast(self.__node_)))
    }
}

impl __hash_iterator_d432 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_0af9 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_4f2a::pointer_to(__hash_node_8139::__get_value(__hash_node_base_57c6::__upcast(self.__node_)))
    }
}

impl __hash_iterator_8e6d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_b4f6 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_03db::pointer_to(__hash_node_d4ca::__get_value(__hash_node_base_1db0::__upcast(self.__node_)))
    }
}

impl __hash_iterator_0631 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_string_usize_ptr::__Cr_pointer_to_pair_const_string_usize_ref_c6216(
            __hash_node_5ff8::__Cr___get_value_9f38e(__hash_node_base_5e66::__Cr___upcast_8afe1(self.__node_)),
        )
    }
}

impl __hash_iterator_fd2b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_b889 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_f1a9::pointer_to(__hash_node_57fd::__get_value(__hash_node_base_b6af::__upcast(self.__node_)))
    }
}

impl __hash_iterator_315b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_f69b {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_201e::pointer_to(__hash_node_0906::__get_value(__hash_node_base_c57a::__upcast(self.__node_)))
    }
}

impl __hash_iterator_ee00 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_c822 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_iterator_ee00_ref(__x: __hash_iterator_ee00, __y: __hash_iterator_ee00) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_6f78_ref(__x: __hash_iterator_6f78, __y: __hash_iterator_6f78) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_c822_ref(__x: __hash_iterator_c822, __y: __hash_iterator_c822) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_e2d2_ref(__x: __hash_iterator_e2d2, __y: __hash_iterator_e2d2) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_0631, __y: __hash_iterator_0631) -> bool { __x.__node_ == __y.__node_ }

#[inline]
pub unsafe fn op_eq___hash_iterator_3a45_ref(__x: __hash_iterator_3a45, __y: __hash_iterator_3a45) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_8302_ref(__x: __hash_iterator_8302, __y: __hash_iterator_8302) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_95b4_ref(__x: __hash_iterator_95b4, __y: __hash_iterator_95b4) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_7c45_ref(__x: __hash_iterator_7c45, __y: __hash_iterator_7c45) -> bool {
    __x.__node_ == __y.__node_
}

impl __hash_iterator_b6d1 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_e817) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_ee00 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_6e6e) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0522 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_deba) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_7c45 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_afdb) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_5131 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_3f9f) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_e2d2 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_92e5) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_6f78 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_8b6f) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_8302 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5ed9_ptr_5bdc9(__node: *mut __hash_node_base_5ed9) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_3747 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_0385) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_d432 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_57c6) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0c20 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_db03_ptr_ff81f(__node: *mut __hash_node_base_db03) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_8e6d {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_1db0) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0631 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_5e66_ptr_937eb(__node: *mut __hash_node_base_5e66) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_fd2b {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_b6af) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_315b {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_c57a) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_3a45 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_9383_ptr_d2f99(__node: *mut __hash_node_base_9383) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_95b4 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_f157) -> Self { Self { __node_: __node } }
}

impl __hash_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base___hash_node_string_void_ptr_pt_e53cd(
        __node: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_c822 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_9947) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_ffa9 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_889a) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0065 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_d60a) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_a7c4 {
    pub __node_: *mut __hash_node_base_e817,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_b533 {
    pub __node_: *mut __hash_node_base_6e6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_1842 {
    pub __node_: *mut __hash_node_base_afdb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_78ab {
    pub __node_: *mut __hash_node_base_3f9f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_2558 {
    pub __node_: *mut __hash_node_base_92e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_b2c8 {
    pub __node_: *mut __hash_node_base_8b6f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_5cea {
    pub __node_: *mut __hash_node_base_db03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_e0e9 {
    pub __node_: *mut __hash_node_base_b6af,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_8e26 {
    pub __node_: *mut __hash_node_base_c57a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_2c4c {
    pub __node_: *mut __hash_node_base_f157,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_ed97 {
    pub __node_: *mut __hash_node_base_9947,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_3e32 {
    pub __node_: *mut __hash_node_base_889a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_670a {
    pub __node_: *mut __hash_node_base_d60a,
}

impl __hash_const_iterator_a7c4 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_b6d1) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_b533 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_ee00) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_1842 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_7c45) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_2558 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_e2d2) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_b2c8 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_6f78) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_d6d5 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_3a45_ref_c4e20(__x: __hash_iterator_3a45) -> Self {
        Self { __node_: __x.__node_ }
    }
}

impl __hash_const_iterator_2c4c {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_95b4) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator___hash_node_string_void_ptr_ptr_ed0bb(
        __x: __hash_iterator___hash_node_string_void_ptr_ptr,
    ) -> Self {
        Self { __node_: __x.__node_ }
    }
}

impl __hash_const_iterator_ed97 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_c822) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_3e32 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_ffa9) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_670a {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_0065) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_78ab {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_a1ab {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_f7c6::__get_value(__hash_node_base_3f9f::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_5cea {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_string_string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_459f::__Cr___get_value_fb96a(__hash_node_base_db03::__Cr___upcast_0e025(self.__node_))
    }
}

impl __hash_const_iterator_e0e9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_b889 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_57fd::__get_value(__hash_node_base_b6af::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_8e26 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_f69b {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_0906::__get_value(__hash_node_base_c57a::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_3e32 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const BuiltinPointerType {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_BuiltinPointerType_void_ptr::__get_value(__hash_node_base_889a::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_670a {
    #[inline]
    pub unsafe fn op_deref(self) -> *const UnionType {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_UnionType_void_ptr::__get_value(__hash_node_base_d60a::__upcast(self.__node_))
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_b533_ref(
    __x: __hash_const_iterator_b533,
    __y: __hash_const_iterator_b533,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_78ab_ref(
    __x: __hash_const_iterator_78ab,
    __y: __hash_const_iterator_78ab,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_8e26_ref(
    __x: __hash_const_iterator_8e26,
    __y: __hash_const_iterator_8e26,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_ed97_ref(
    __x: __hash_const_iterator_ed97,
    __y: __hash_const_iterator_ed97,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_e0e9_ref(
    __x: __hash_const_iterator_e0e9,
    __y: __hash_const_iterator_e0e9,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_5cea_ref(
    __x: __hash_const_iterator_5cea,
    __y: __hash_const_iterator_5cea,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(
    __x: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    __y: __hash_const_iterator___hash_node_string_void_ptr_ptr,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_ne(__x: __hash_const_iterator_b533, __y: __hash_const_iterator_b533) -> bool {
    !op_eq___hash_const_iterator_b533_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_ed97_ref(
    __x: __hash_const_iterator_ed97,
    __y: __hash_const_iterator_ed97,
) -> bool {
    !op_eq___hash_const_iterator_ed97_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(
    __x: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    __y: __hash_const_iterator___hash_node_string_void_ptr_ptr,
) -> bool {
    !op_eq___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(__x, __y)
}

impl __hash_const_iterator_78ab {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_3f9f) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_5cea {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_db03) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_e0e9 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_b6af) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_8e26 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_c57a) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base___hash_node_string_void_ptr_pt_e5fe7(
        __node: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) -> Self {
        Self { __node_: __node }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_5c97 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_f83b {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_e918 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_f992 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_f97e {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_e82d {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_d691 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_08a7 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_a69a {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_8342 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_08ef {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_290e {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_b756 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_84da {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_191f {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_5c5e {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_b79c {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_e3e5 {
    pub __size_: usize,
}

impl __bucket_list_deallocator_5c97 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_f83b {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_e918 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_f992 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_f97e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_e82d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_d691 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_08a7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_new_3281c() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_8342 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_08ef {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_new_5f02e() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_290e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_new_2d2f9() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b756 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_84da {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr_new_c2625() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_191f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_0095 {
    #[inline]
    pub unsafe fn __Cr_new_02b5e() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_5c5e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b79c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_e3e5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn new___bucket_list_deallocator_b6cf_ref(__x: *mut Self) -> Self {
        Self { __size_: __exchange_usize_i32(&raw mut (*__x).__size_, 0) }
    }
}

impl __bucket_list_deallocator_b79c {
    #[inline]
    pub unsafe fn new___bucket_list_deallocator_b79c_ref(__x: *mut Self) -> Self {
        Self { __size_: __exchange_usize_i32(&raw mut (*__x).__size_, 0) }
    }
}

impl __bucket_list_deallocator_e3e5 {
    #[inline]
    pub unsafe fn new___bucket_list_deallocator_e3e5_ref(__x: *mut Self) -> Self {
        Self { __size_: __exchange_usize_i32(&raw mut (*__x).__size_, 0) }
    }
}

impl __bucket_list_deallocator_5c97 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_f83b {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_e918 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_f992 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_f97e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_e82d {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_d691 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_08a7 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_size_995d3(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_8342 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_08ef {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_290e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_size_7bf27(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_b756 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_84da {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_191f {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_5c5e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_b79c {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_e3e5 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_5c97 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_f83b {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_e918 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_f992 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_f97e {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_d691 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_08a7 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_size_const_aedab(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_8342 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_08ef {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_size_const_f9bb2(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_290e {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_size_const_ec82b(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_b756 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_84da {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr_size_const_81bc4(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_191f {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_0095 {
    #[inline]
    pub unsafe fn __Cr_size_const_71c70(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_5c5e {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_b79c {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_e3e5 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_5c97 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_c9cb { this as *mut allocator_c9cb }
}

impl __bucket_list_deallocator_f83b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ca71 { this as *mut allocator_ca71 }
}

impl __bucket_list_deallocator_e918 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_a2f3 { this as *mut allocator_a2f3 }
}

impl __bucket_list_deallocator_f992 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_f322 { this as *mut allocator_f322 }
}

impl __bucket_list_deallocator_f97e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_fc92 { this as *mut allocator_fc92 }
}

impl __bucket_list_deallocator_e82d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_1edc { this as *mut allocator_1edc }
}

impl __bucket_list_deallocator_d691 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_6849 { this as *mut allocator_6849 }
}

impl __bucket_list_deallocator_08a7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_f0b0 { this as *mut allocator_f0b0 }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr___alloc_37277(this: *mut Self) -> *mut allocator_aecf { this as *mut allocator_aecf }
}

impl __bucket_list_deallocator_8342 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_e981 { this as *mut allocator_e981 }
}

impl __bucket_list_deallocator_08ef {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_1d30 { this as *mut allocator_1d30 }
}

impl __bucket_list_deallocator_290e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ed76 { this as *mut allocator_ed76 }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr___alloc_e5dfd(this: *mut Self) -> *mut allocator_adf1 { this as *mut allocator_adf1 }
}

impl __bucket_list_deallocator_b756 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_fe2a { this as *mut allocator_fe2a }
}

impl __bucket_list_deallocator_84da {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_42b7 { this as *mut allocator_42b7 }
}

impl __bucket_list_deallocator_191f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_05f1 { this as *mut allocator_05f1 }
}

impl __bucket_list_deallocator_5c5e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_b5c4 { this as *mut allocator_b5c4 }
}

impl __bucket_list_deallocator_b79c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_2df5 { this as *mut allocator_2df5 }
}

impl __bucket_list_deallocator_e3e5 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_16e1 { this as *mut allocator_16e1 }
}

impl __bucket_list_deallocator_5c97 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_e817) {
        allocator_traits_c849::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_f83b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_6e6e) {
        allocator_traits_9458::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_e918 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_deba) {
        allocator_traits_4d1f::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_f992 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_afdb) {
        allocator_traits_cc9e::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_f97e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_3f9f) {
        allocator_traits_e17f::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_e82d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_d0b8) {
        allocator_traits_ed8a::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_d691 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_92e5) {
        allocator_traits_dfb6::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_08a7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_8b6f) {
        allocator_traits_3bac::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_a69a {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_5ed9_ptr_ptr_8ed40(this: *mut Self, __p: *mut *mut __hash_node_base_5ed9) {
        allocator_traits_c916::__Cr_deallocate_allocator_aecf_ref___hash_node_base_5ed9_ptr_pt_93620(
            Self::__Cr___alloc_37277(this),
            __p,
            *Self::__Cr_size_995d3(this),
        );
    }
}

impl __bucket_list_deallocator_8342 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_0385) {
        allocator_traits_3448::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_08ef {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_57c6) {
        allocator_traits_3326::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_290e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_1db0) {
        allocator_traits_09db::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_5e66_ptr_ptr_d65d6(this: *mut Self, __p: *mut *mut __hash_node_base_5e66) {
        allocator_traits_7034::__Cr_deallocate_allocator_adf1_ref___hash_node_base_5e66_ptr_pt_a0ee4(
            Self::__Cr___alloc_e5dfd(this),
            __p,
            *Self::__Cr_size_7bf27(this),
        );
    }
}

impl __bucket_list_deallocator_b756 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_b6af) {
        allocator_traits_e229::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_84da {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_c57a) {
        allocator_traits_446c::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_191f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_f157) {
        allocator_traits_caf8::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_5c5e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_9947) {
        allocator_traits_a1c7::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_b79c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_889a) {
        allocator_traits_214a::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_e3e5 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_d60a) {
        allocator_traits_ff93::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_0eee {
    pub __na_: *mut allocator_5322,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_da7d {
    pub __na_: *mut allocator_aeae,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_f611 {
    pub __na_: *mut allocator_fa56,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_022c {
    pub __na_: *mut allocator_9ae8,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_5f64 {
    pub __na_: *mut allocator_5d46,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_68c9 {
    pub __na_: *mut allocator_4e65,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_2a34 {
    pub __na_: *mut allocator_a5f0,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_7f58 {
    pub __na_: *mut allocator_a10f,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_fb22 {
    pub __na_: *mut allocator_617b,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_56b4 {
    pub __na_: *mut allocator_e4eb,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_c28e {
    pub __na_: *mut allocator_d05e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_2beb {
    pub __na_: *mut allocator_9476,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_4a5c {
    pub __na_: *mut allocator_cab2,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_ae10 {
    pub __na_: *mut allocator_4602,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_eb78 {
    pub __na_: *mut allocator_9344,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_6199 {
    pub __na_: *mut allocator___hash_node_Block_ptr_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_a145 {
    pub __na_: *mut allocator_9202,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_daab {
    pub __na_: *mut allocator___hash_node_UnionType_void_ptr,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_0eee {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5322, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_da7d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_aeae, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_f611 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_fa56, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_022c {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9ae8, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_5f64 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5d46, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_68c9 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4e65, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_2a34 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_a5f0, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_7f58 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_a10f_ref_bool_1e5a4(__na: *mut allocator_a10f, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_fb22 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_617b, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_56b4 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e4eb, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_a84b {
    #[inline]
    pub unsafe fn __Cr_new_allocator_0e5e_ref_bool_b1d05(__na: *mut allocator_0e5e, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_c28e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_d05e, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_2beb {
    #[inline]
    pub unsafe fn __Cr_new_allocator_9476_ref_bool_6e798(__na: *mut allocator_9476, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_4a5c {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_cab2, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_ae10 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4602, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_73da {
    #[inline]
    pub unsafe fn __Cr_new_allocator_13de_ref_bool_21c49(__na: *mut allocator_13de, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_eb78 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9344, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_3557 {
    #[inline]
    pub unsafe fn __Cr_new_allocator___hash_node_string_void_ptr_ref_bool_6e220(
        __na: *mut allocator___hash_node_string_void_ptr,
        __constructed: bool,
    ) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_6199 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___hash_node_Block_ptr_void_ptr, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_a145 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9202, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_daab {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___hash_node_UnionType_void_ptr, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_0eee {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_const_ClassType_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_46d2::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_da7d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_const_Macro_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_e50a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_f611 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_2dd3) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_fcf9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_022c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_3120) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4491::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_5f64 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_f7c6) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_73ed::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_68c9 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_0053) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_f8bd::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_2a34 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_0f90) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_1cd9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_7f58 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_0dda) {
        if (*this).__value_constructed {
            allocator_traits_342b::destroy_pair_const_string_bool_0(
                *(*this).__na_,
                __hash_node_0dda::__Cr___get_value_d6bb3(__p),
            );
            __destroy_at_2a9c(__p);
        }
        if !__p.is_null() {
            allocator_traits_342b::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_fb22 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_8859) {
        if (*this).__value_constructed {
            allocator_traits_06d9::destroy_693e(*(*this).__na_, __hash_node_8859::__get_value(__p));
            __destroy_at_e3b5(__p);
        }
        if !__p.is_null() {
            allocator_traits_06d9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_56b4 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_8139) {
        if (*this).__value_constructed {
            allocator_traits_3401::destroy_ce09(*(*this).__na_, __hash_node_8139::__get_value(__p));
            __destroy_at_2c4c(__p);
        }
        if !__p.is_null() {
            allocator_traits_3401::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_c28e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_d4ca) {
        if (*this).__value_constructed {
            allocator_traits_cdeb::destroy_bb72(*(*this).__na_, __hash_node_d4ca::__get_value(__p));
            __destroy_at_fae8(__p);
        }
        if !__p.is_null() {
            allocator_traits_cdeb::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_2beb {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_5ff8) {
        if (*this).__value_constructed {
            allocator_traits_77e5::__Cr_destroy_pair_const_string_usize_0_allocator_9476_ref_pair_const_string_usize_ptr__9cd46(*(*this).__na_, __hash_node_5ff8::__Cr___get_value_9f38e(__p));
            __destroy_at_2d5b(__p);
        }
        if !__p.is_null() {
            allocator_traits_77e5::__Cr_deallocate_allocator_9476_ref___hash_node_5ff8_ptr_usize_4b766(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor_4a5c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_57fd) {
        if (*this).__value_constructed {
            allocator_traits_c460::destroy_a6c3(*(*this).__na_, __hash_node_57fd::__get_value(__p));
            __destroy_at_db93(__p);
        }
        if !__p.is_null() {
            allocator_traits_c460::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_ae10 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_0906) {
        if (*this).__value_constructed {
            allocator_traits_941a::destroy_eb64(*(*this).__na_, __hash_node_0906::__get_value(__p));
            __destroy_at_b309(__p);
        }
        if !__p.is_null() {
            allocator_traits_941a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_eb78 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_30c1) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_ceed::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_6199 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_Block_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_8ed2::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_a145 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_BuiltinPointerType_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_cd13::destroy_BuiltinPointerType_0(
                *(*this).__na_,
                __hash_node_BuiltinPointerType_void_ptr::__get_value(__p),
            );
            __destroy_at_9570(__p);
        }
        if !__p.is_null() {
            allocator_traits_cd13::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_daab {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_UnionType_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_3276::destroy_UnionType_0(
                *(*this).__na_,
                __hash_node_UnionType_void_ptr::__get_value(__p),
            );
            __destroy_at___hash_node_UnionType_void_ptr(__p);
        }
        if !__p.is_null() {
            allocator_traits_3276::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6a05 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_2d5b,
    pub __first_node_: __hash_node_base_e817,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_6a05 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_6a05) { __hash_table_6a05::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_const_Macro_ptr_58cf {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_a39c,
    pub __first_node_: __hash_node_base_6e6e,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_const_Macro_ptr_58cf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_const_Macro_ptr_58cf) { __hash_table_const_Macro_ptr_58cf::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_adc8 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_c88e,
    pub __first_node_: __hash_node_base_deba,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_adc8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_adc8) { __hash_table_adc8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d359 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_a451,
    pub __first_node_: __hash_node_base_afdb,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_d359 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_d359) { __hash_table_d359::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9e14 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_3f40,
    pub __first_node_: __hash_node_base_3f9f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_9e14 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_9e14) { __hash_table_9e14::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_95e2 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_6d15,
    pub __first_node_: __hash_node_base_d0b8,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_95e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_95e2) { __hash_table_95e2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_caa5 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_0fca,
    pub __first_node_: __hash_node_base_92e5,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_caa5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_caa5) { __hash_table_caa5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_179b {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_b264,
    pub __first_node_: __hash_node_base_8b6f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_179b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_179b) { __hash_table_179b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_29a1 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_6821,
    pub __first_node_: __hash_node_base_5ed9,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_29a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_29a1) { __hash_table_29a1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_5d2b {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_2608,
    pub __first_node_: __hash_node_base_0385,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_5d2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_5d2b) { __hash_table_5d2b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_05a1 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_7e8e,
    pub __first_node_: __hash_node_base_57c6,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_05a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_05a1) { __hash_table_05a1::dtor(this) }
}

impl rt::Destroy for __hash_table_67aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_67aa) { __hash_table_67aa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_46de {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_1e64,
    pub __first_node_: __hash_node_base_1db0,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_46de {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_46de) { __hash_table_46de::dtor(this) }
}

impl rt::Destroy for __hash_table_9907 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_9907) { __hash_table_9907::__Cr_dtor_52833(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_5868 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_2209,
    pub __first_node_: __hash_node_base_b6af,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_5868 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_5868) { __hash_table_5868::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_251f {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_8d79,
    pub __first_node_: __hash_node_base_c57a,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_251f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_251f) { __hash_table_251f::dtor(this) }
}

impl rt::Destroy for __hash_table_c4d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_c4d3) { __hash_table_c4d3::__Cr_dtor_3b488(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4eec {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_19e2,
    pub __first_node_: __hash_node_base_f157,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_4eec {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_4eec) { __hash_table_4eec::dtor(this) }
}

impl rt::Destroy for __hash_table_string_e946 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_string_e946) { __hash_table_string_e946::__Cr_dtor_4b3ed(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_Block_ptr_6073 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_a298,
    pub __first_node_: __hash_node_base_9947,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_Block_ptr_6073 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_Block_ptr_6073) { __hash_table_Block_ptr_6073::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d3ae {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_978a,
    pub __first_node_: __hash_node_base_889a,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_d3ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_d3ae) { __hash_table_d3ae::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_UnionType_132e {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_cf93,
    pub __first_node_: __hash_node_base_d60a,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl rt::Destroy for __hash_table_UnionType_132e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table_UnionType_132e) { __hash_table_UnionType_132e::dtor(this) }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_size_ccab5(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_size_762ee(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_size_6e912(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_size_b8f79(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_size_d31e8(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_size_const_af46b(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_const_ClassType_ptr {
        this as *mut hash_const_ClassType_ptr
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_const_Macro_ptr { this as *mut hash_const_Macro_ptr }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_12fa {
        this as *mut __unordered_map_hasher_12fa
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_de6b {
        this as *mut __unordered_map_hasher_de6b
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_70f9 {
        this as *mut __unordered_map_hasher_70f9
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_const_Field_ptr_3a25 {
        this as *mut __unordered_map_hasher_const_Field_ptr_3a25
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_const_Value_ptr_2b17 {
        this as *mut __unordered_map_hasher_const_Value_ptr_2b17
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_hash_function_6e65d(this: *mut Self) -> *mut __unordered_map_hasher_string_1461 {
        this as *mut __unordered_map_hasher_string_1461
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_1a24 {
        this as *mut __unordered_map_hasher_string_1a24
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_f69d {
        this as *mut __unordered_map_hasher_string_f69d
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_hash_function_b03b3(this: *mut Self) -> *mut __unordered_map_hasher_string_aebe {
        this as *mut __unordered_map_hasher_string_aebe
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_9f9b {
        this as *mut __unordered_map_hasher_string_9f9b
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_hash_function_92675(this: *mut Self) -> *mut __unordered_map_hasher_string_3c4e {
        this as *mut __unordered_map_hasher_string_3c4e
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_f8db {
        this as *mut __unordered_map_hasher_f8db
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_3f56 {
        this as *mut __unordered_map_hasher_3f56
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_hash_function_3634e(this: *mut Self) -> *mut __unordered_map_hasher_usize_4400 {
        this as *mut __unordered_map_hasher_usize_4400
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_Callable_ptr_2295 {
        this as *mut __unordered_map_hasher_Callable_ptr_2295
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_hash_function_2d41f(this: *mut Self) -> *mut hash_string { this as *mut hash_string }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_Block_ptr { this as *mut hash_Block_ptr }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_BuiltinPointerType {
        this as *mut hash_BuiltinPointerType
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_UnionType { this as *mut hash_UnionType }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_70f9 {
        this as *const __unordered_map_hasher_70f9
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_string_aebe {
        this as *const __unordered_map_hasher_string_aebe
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_f8db {
        this as *const __unordered_map_hasher_f8db
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_3f56 {
        this as *const __unordered_map_hasher_3f56
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_hash_function_const_d1435(this: *const Self) -> *const hash_string { this as *const hash_string }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_0f182(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_ed12a(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_af0f7(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_43e15(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_83ae2(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_const_ClassType_ptr {
        this as *mut equal_to_const_ClassType_ptr
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_const_Macro_ptr { this as *mut equal_to_const_Macro_ptr }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_5ded { this as *mut __unordered_map_equal_5ded }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_bdea { this as *mut __unordered_map_equal_bdea }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_ea7d { this as *mut __unordered_map_equal_ea7d }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_const_Field_ptr_d8f8 {
        this as *mut __unordered_map_equal_const_Field_ptr_d8f8
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_const_Value_ptr_fff4 {
        this as *mut __unordered_map_equal_const_Value_ptr_fff4
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_key_eq_d4cc3(this: *mut Self) -> *mut __unordered_map_equal_string_7c9c {
        this as *mut __unordered_map_equal_string_7c9c
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_0676 {
        this as *mut __unordered_map_equal_string_0676
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_b90f {
        this as *mut __unordered_map_equal_string_b90f
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_key_eq_557a3(this: *mut Self) -> *mut __unordered_map_equal_string_4cc3 {
        this as *mut __unordered_map_equal_string_4cc3
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_7e8d {
        this as *mut __unordered_map_equal_string_7e8d
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_key_eq_2badc(this: *mut Self) -> *mut __unordered_map_equal_string_e87e {
        this as *mut __unordered_map_equal_string_e87e
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_3836 { this as *mut __unordered_map_equal_3836 }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_b715 { this as *mut __unordered_map_equal_b715 }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_key_eq_5646c(this: *mut Self) -> *mut __unordered_map_equal_usize_b1d6 {
        this as *mut __unordered_map_equal_usize_b1d6
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_Callable_ptr_b6aa {
        this as *mut __unordered_map_equal_Callable_ptr_b6aa
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_key_eq_e42bc(this: *mut Self) -> *mut equal_to_string { this as *mut equal_to_string }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_Block_ptr { this as *mut equal_to_Block_ptr }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_BuiltinPointerType {
        this as *mut equal_to_BuiltinPointerType
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_UnionType { this as *mut equal_to_UnionType }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_ea7d {
        this as *const __unordered_map_equal_ea7d
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_string_4cc3 {
        this as *const __unordered_map_equal_string_4cc3
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_3836 {
        this as *const __unordered_map_equal_3836
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_b715 {
        this as *const __unordered_map_equal_b715
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_key_eq_const_5b2b8(this: *const Self) -> *const equal_to_string {
        this as *const equal_to_string
    }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5322 { this as *mut allocator_5322 }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_aeae { this as *mut allocator_aeae }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_fa56 { this as *mut allocator_fa56 }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9ae8 { this as *mut allocator_9ae8 }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5d46 { this as *mut allocator_5d46 }
}

impl __hash_table_95e2 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_8ea8 { this as *mut allocator_8ea8 }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4e65 { this as *mut allocator_4e65 }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_a5f0 { this as *mut allocator_a5f0 }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_87a35(this: *mut Self) -> *mut allocator_a10f { this as *mut allocator_a10f }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_617b { this as *mut allocator_617b }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e4eb { this as *mut allocator_e4eb }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_d05e { this as *mut allocator_d05e }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_9a58b(this: *mut Self) -> *mut allocator_9476 { this as *mut allocator_9476 }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_cab2 { this as *mut allocator_cab2 }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4602 { this as *mut allocator_4602 }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9344 { this as *mut allocator_9344 }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___hash_node_Block_ptr_void_ptr {
        this as *mut allocator___hash_node_Block_ptr_void_ptr
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9202 { this as *mut allocator_9202 }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___hash_node_UnionType_void_ptr {
        this as *mut allocator___hash_node_UnionType_void_ptr
    }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn __emplace_unique_const_ClassType_ptr(this: *mut Self, __args: *mut *const ClassType) -> pair_0c65 {
        __try_key_extraction_5f98(
            __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792 { this_: this },
            __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn __emplace_unique_Macro_ptr_ref(this: *mut Self, __args: *const *const Macro) -> pair_a6d0 {
        __try_key_extraction_const_Macro_ptr_bd0a(
            __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792 { this_: this },
            __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn __emplace_unique_4f94(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_ClassType_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_2054 {
        __try_key_extraction_5f61(
            __hash_table_adc8___emplace_unique_4f94_Lambda_792 { this_: this },
            __hash_table_adc8___emplace_unique_4f94_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_Declarable_ptr_usize(
        this: *mut Self,
        __args: *mut __Cr_pair_const_Declarable_ptr_usize_df493,
    ) -> pair_e2c0 {
        __try_key_extraction_2b7d(
            __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792 { this_: this },
            __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn __emplace_unique_1449(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
        __args_3: *mut tuple,
    ) -> pair_d765 {
        __try_key_extraction_54e0(
            __hash_table_9e14___emplace_unique_1449_Lambda_792 { this_: this },
            __hash_table_9e14___emplace_unique_1449_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_038b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_Expression_ptr_ref_be346,
        __args_3: *mut tuple,
    ) -> pair_d765 {
        __try_key_extraction_3d9c(
            __hash_table_9e14___emplace_unique_038b_Lambda_792 { this_: this },
            __hash_table_9e14___emplace_unique_038b_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_Field_ptr_usize(
        this: *mut Self,
        __args: *mut __Cr_pair_const_Field_ptr_usize_5a304,
    ) -> pair_7c13 {
        __try_key_extraction_const_Field_ptr_c478(
            __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792 { this_: this },
            __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_Value_ptr_usize(
        this: *mut Self,
        __args: *mut __Cr_pair_const_Value_ptr_usize_4884e,
    ) -> pair_2f16 {
        __try_key_extraction_const_Value_ptr_cdd7(
            __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792 { this_: this },
            __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __emplace_unique_e4f5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_35fc {
        __try_key_extraction_string_Lambda_98b8(
            __hash_table_29a1___emplace_unique_e4f5_Lambda_792 { this_: this },
            __hash_table_29a1___emplace_unique_e4f5_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn __emplace_unique_3f14(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_d8d9 {
        __try_key_extraction_string_Lambda_0b44(
            __hash_table_5d2b___emplace_unique_3f14_Lambda_792 { this_: this },
            __hash_table_5d2b___emplace_unique_3f14_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn __emplace_unique_bb12(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_06fa {
        __try_key_extraction_string_Lambda_7a3a(
            __hash_table_05a1___emplace_unique_bb12_Lambda_792 { this_: this },
            __hash_table_05a1___emplace_unique_bb12_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_string_ref(
        this: *mut Self,
        __args: *const pair_const_string_string,
    ) -> pair_9d8a {
        __try_key_extraction_string_Lambda_d1b2(
            __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792 { this_: this },
            __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn __emplace_unique_39e7(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_4b48 {
        __try_key_extraction_string_Lambda_c1ec(
            __hash_table_46de___emplace_unique_39e7_Lambda_792 { this_: this },
            __hash_table_46de___emplace_unique_39e7_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __emplace_unique_43a4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_d049 {
        __try_key_extraction_string_Lambda_c16c(
            __hash_table_9907___emplace_unique_43a4_Lambda_792 { this_: this },
            __hash_table_9907___emplace_unique_43a4_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn __emplace_unique_c034(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_vector_const_Type_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_d459 {
        __try_key_extraction_0ef1(
            __hash_table_5868___emplace_unique_c034_Lambda_792 { this_: this },
            __hash_table_5868___emplace_unique_c034_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn __emplace_unique_b820(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_vector_const_Type_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_2246 {
        __try_key_extraction_e997(
            __hash_table_251f___emplace_unique_b820_Lambda_792 { this_: this },
            __hash_table_251f___emplace_unique_b820_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_usize_usize(this: *mut Self, __args: *mut pair_usize_usize) -> pair_e9ac {
        __try_key_extraction_usize_Lambda_4b17(
            __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792 { this_: this },
            __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn __emplace_unique_pair_Callable_ptr_usize(
        this: *mut Self,
        __args: *mut pair_Callable_ptr_usize,
    ) -> pair_00ca {
        __try_key_extraction_Callable_ptr_3b07(
            __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792 { this_: this },
            __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_790_29ac6(
        this: *mut Self,
        __args: *const string,
    ) -> pair_737e {
        __Cr___try_key_extraction_string_Lambda_Lambda_string_ref_Lambda_Lambda_string_ref_106_3240a(
            __hash_table_string_e946___emplace_unique_string_ref_Lambda_792 { this_: this },
            __hash_table_string_e946___emplace_unique_string_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn __emplace_unique_Block_ptr_ref(this: *mut Self, __args: *const *mut Block) -> pair_594f {
        __try_key_extraction_Block_ptr_Lambda_c3ee(
            __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792 { this_: this },
            __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn __emplace_unique_BuiltinPointerType(this: *mut Self, __args: *mut BuiltinPointerType) -> pair_98b4 {
        __try_key_extraction_4541(
            __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792 { this_: this },
            __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn __emplace_unique_UnionType(this: *mut Self, __args: *mut UnionType) -> pair_3795 {
        __try_key_extraction_UnionType_Lambda_83d8(
            __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792 { this_: this },
            __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_Block_ptr_6073,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9907___emplace_unique_43a4_Lambda_792 {
    pub this_: *mut __hash_table_9907,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_string_e946___emplace_unique_string_ref_Lambda_792 {
    pub this_: *mut __hash_table_string_e946,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_5d2b___emplace_unique_3f14_Lambda_792 {
    pub this_: *mut __hash_table_5d2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792 {
    pub this_: *mut __hash_table_c4d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_5868___emplace_unique_c034_Lambda_792 {
    pub this_: *mut __hash_table_5868,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9e14___emplace_unique_1449_Lambda_792 {
    pub this_: *mut __hash_table_9e14,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9e14___emplace_unique_038b_Lambda_792 {
    pub this_: *mut __hash_table_9e14,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792 {
    pub this_: *mut __hash_table_d359,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_46de___emplace_unique_39e7_Lambda_792 {
    pub this_: *mut __hash_table_46de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_29a1___emplace_unique_e4f5_Lambda_792 {
    pub this_: *mut __hash_table_29a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792 {
    pub this_: *mut __hash_table_6a05,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792 {
    pub this_: *mut __hash_table_caa5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_adc8___emplace_unique_4f94_Lambda_792 {
    pub this_: *mut __hash_table_adc8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_05a1___emplace_unique_bb12_Lambda_792 {
    pub this_: *mut __hash_table_05a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_251f___emplace_unique_b820_Lambda_792 {
    pub this_: *mut __hash_table_251f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792 {
    pub this_: *mut __hash_table_4eec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792 {
    pub this_: *mut __hash_table_UnionType_132e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792 {
    pub this_: *mut __hash_table_67aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_const_Macro_ptr_58cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792 {
    pub this_: *mut __hash_table_d3ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792 {
    pub this_: *mut __hash_table_179b,
}

impl __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const ClassType, __args2: *mut *const ClassType) -> pair_0c65 {
        let hash: usize = (*__hash_table_6a05::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_6a05::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_e817>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_2d5b::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_e817::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_e817::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_e817::__hash(nd) == hash
                            && (*__hash_table_6a05::key_eq((*this).this_)).call(
                                *__hash_node_const_ClassType_ptr_void_ptr::__get_value(
                                    __hash_node_base_e817::__upcast(nd),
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
                let mut h = __hash_table_6a05::__construct_node_hash_const_ClassType_ptr((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_6a05::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_6a05::max_load_factor((*this).this_)
                {
                    __hash_table_6a05::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_6a05::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_6a05::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_6a05::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_2d5b::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_e817::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_6e55::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_e817::__ptr(unique_ptr_6e55::get(&raw const h) as *mut __hash_node_base_e817);
                    // fix up __bucket_list_
                    *unique_ptr_2d5b::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_6e55::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_2d5b::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_e817::__hash((*unique_ptr_6e55::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_e817::__ptr(
                            unique_ptr_6e55::get(&raw const h) as *mut __hash_node_base_e817
                        );
                    }
                } else {
                    (*unique_ptr_6e55::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_6e55::get(&raw const h) as *mut __hash_node_base_e817;
                }
                nd = unique_ptr_6e55::release(&raw mut h) as *mut __hash_node_base_e817;
                // increment size
                let p_2 = __hash_table_6a05::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_0c65::new_228c(__hash_iterator_b6d1::new(nd), inserted)
    }
}

impl __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *const Macro, __args2: *const *const Macro) -> pair_a6d0 {
        let hash: usize = (*__hash_table_const_Macro_ptr_58cf::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_const_Macro_ptr_58cf::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_6e6e>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_a39c::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_6e6e::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_6e6e::__hash(nd) == hash
                            && (*__hash_table_const_Macro_ptr_58cf::key_eq((*this).this_)).call(
                                *__hash_node_const_Macro_ptr_void_ptr::__get_value(__hash_node_base_6e6e::__upcast(nd)),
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
                let mut h = __hash_table_const_Macro_ptr_58cf::__construct_node_hash_Macro_ptr_ref(
                    (*this).this_,
                    hash,
                    __args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_const_Macro_ptr_58cf::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_const_Macro_ptr_58cf::max_load_factor((*this).this_)
                {
                    __hash_table_const_Macro_ptr_58cf::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_const_Macro_ptr_58cf::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_const_Macro_ptr_58cf::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_const_Macro_ptr_58cf::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_a39c::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_6e6e::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_fa59::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_6e6e::__ptr(unique_ptr_fa59::get(&raw const h) as *mut __hash_node_base_6e6e);
                    // fix up __bucket_list_
                    *unique_ptr_a39c::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_fa59::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_a39c::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_6e6e::__hash((*unique_ptr_fa59::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_6e6e::__ptr(
                            unique_ptr_fa59::get(&raw const h) as *mut __hash_node_base_6e6e
                        );
                    }
                } else {
                    (*unique_ptr_fa59::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_fa59::get(&raw const h) as *mut __hash_node_base_6e6e;
                }
                nd = unique_ptr_fa59::release(&raw mut h) as *mut __hash_node_base_6e6e;
                // increment size
                let p_2 = __hash_table_const_Macro_ptr_58cf::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_a6d0::new_d46c(__hash_iterator_ee00::new(nd), inserted)
    }
}

impl __hash_table_adc8___emplace_unique_4f94_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const ClassType,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_ClassType_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_2054 {
        let hash: usize = (*__hash_table_adc8::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_adc8::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_deba>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_c88e::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_deba::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_deba::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_deba::__hash(nd) == hash
                            && (*__hash_table_adc8::key_eq((*this).this_))
                                .call(*__hash_node_2dd3::__get_value(__hash_node_base_deba::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_adc8::__construct_node_hash_1723((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_adc8::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_adc8::max_load_factor((*this).this_)
                {
                    __hash_table_adc8::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_adc8::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_adc8::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_adc8::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_c88e::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_deba::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c752::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_deba::__ptr(unique_ptr_c752::get(&raw const h) as *mut __hash_node_base_deba);
                    // fix up __bucket_list_
                    *unique_ptr_c88e::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_c752::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_c88e::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_deba::__hash((*unique_ptr_c752::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_deba::__ptr(
                            unique_ptr_c752::get(&raw const h) as *mut __hash_node_base_deba
                        );
                    }
                } else {
                    (*unique_ptr_c752::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c752::get(&raw const h) as *mut __hash_node_base_deba;
                }
                nd = unique_ptr_c752::release(&raw mut h) as *mut __hash_node_base_deba;
                // increment size
                let p_2 = __hash_table_adc8::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2054::new_f6f4(__hash_iterator_0522::new(nd), inserted)
    }
}

impl __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Declarable,
        __args2: *mut __Cr_pair_const_Declarable_ptr_usize_df493,
    ) -> pair_e2c0 {
        let hash: usize = (*__hash_table_d359::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_d359::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_afdb>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_a451::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_afdb::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_afdb::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_afdb::__hash(nd) == hash
                            && (*__hash_table_d359::key_eq((*this).this_))
                                .call(*__hash_node_3120::__get_value(__hash_node_base_afdb::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_d359::__construct_node_hash_pair_const_Declarable_ptr_usize(
                    (*this).this_,
                    hash,
                    __args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_d359::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_d359::max_load_factor((*this).this_)
                {
                    __hash_table_d359::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_d359::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_d359::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_d359::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_a451::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_afdb::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_0f00::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_afdb::__ptr(unique_ptr_0f00::get(&raw const h) as *mut __hash_node_base_afdb);
                    // fix up __bucket_list_
                    *unique_ptr_a451::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_0f00::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_a451::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_afdb::__hash((*unique_ptr_0f00::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_afdb::__ptr(
                            unique_ptr_0f00::get(&raw const h) as *mut __hash_node_base_afdb
                        );
                    }
                } else {
                    (*unique_ptr_0f00::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_0f00::get(&raw const h) as *mut __hash_node_base_afdb;
                }
                nd = unique_ptr_0f00::release(&raw mut h) as *mut __hash_node_base_afdb;
                // increment size
                let p_2 = __hash_table_d359::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e2c0::new_3711(__hash_iterator_7c45::new(nd), inserted)
    }
}

impl __hash_table_9e14___emplace_unique_1449_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Expression,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
        __args2_4: *mut tuple,
    ) -> pair_d765 {
        let hash: usize = (*__hash_table_9e14::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_9e14::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_3f9f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_3f40::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_3f9f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_3f9f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_3f9f::__hash(nd) == hash
                            && (*__hash_table_9e14::key_eq((*this).this_))
                                .call(*__hash_node_f7c6::__get_value(__hash_node_base_3f9f::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_9e14::__construct_node_hash_3a4f((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9e14::max_load_factor((*this).this_)
                {
                    __hash_table_9e14::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9e14::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9e14::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_3f40::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_3f9f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a644::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_3f9f::__ptr(unique_ptr_a644::get(&raw const h) as *mut __hash_node_base_3f9f);
                    // fix up __bucket_list_
                    *unique_ptr_3f40::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_a644::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_3f40::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_3f9f::__hash((*unique_ptr_a644::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_3f9f::__ptr(
                            unique_ptr_a644::get(&raw const h) as *mut __hash_node_base_3f9f
                        );
                    }
                } else {
                    (*unique_ptr_a644::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a644::get(&raw const h) as *mut __hash_node_base_3f9f;
                }
                nd = unique_ptr_a644::release(&raw mut h) as *mut __hash_node_base_3f9f;
                // increment size
                let p_2 = __hash_table_9e14::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d765::new_5cad(__hash_iterator_5131::new(nd), inserted)
    }
}

impl __hash_table_9e14___emplace_unique_038b_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Expression,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_Expression_ptr_ref_be346,
        __args2_4: *mut tuple,
    ) -> pair_d765 {
        let hash: usize = (*__hash_table_9e14::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_9e14::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_3f9f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_3f40::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_3f9f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_3f9f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_3f9f::__hash(nd) == hash
                            && (*__hash_table_9e14::key_eq((*this).this_))
                                .call(*__hash_node_f7c6::__get_value(__hash_node_base_3f9f::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_9e14::__construct_node_hash_e329((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9e14::max_load_factor((*this).this_)
                {
                    __hash_table_9e14::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_9e14::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9e14::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9e14::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_3f40::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_3f9f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a644::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_3f9f::__ptr(unique_ptr_a644::get(&raw const h) as *mut __hash_node_base_3f9f);
                    // fix up __bucket_list_
                    *unique_ptr_3f40::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_a644::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_3f40::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_3f9f::__hash((*unique_ptr_a644::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_3f9f::__ptr(
                            unique_ptr_a644::get(&raw const h) as *mut __hash_node_base_3f9f
                        );
                    }
                } else {
                    (*unique_ptr_a644::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a644::get(&raw const h) as *mut __hash_node_base_3f9f;
                }
                nd = unique_ptr_a644::release(&raw mut h) as *mut __hash_node_base_3f9f;
                // increment size
                let p_2 = __hash_table_9e14::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d765::new_5cad(__hash_iterator_5131::new(nd), inserted)
    }
}

impl __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Field,
        __args2: *mut __Cr_pair_const_Field_ptr_usize_5a304,
    ) -> pair_7c13 {
        let hash: usize = (*__hash_table_caa5::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_caa5::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_92e5>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_0fca::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_92e5::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_92e5::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_92e5::__hash(nd) == hash
                            && (*__hash_table_caa5::key_eq((*this).this_))
                                .call(*__hash_node_0053::__get_value(__hash_node_base_92e5::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_caa5::__construct_node_hash_pair_const_Field_ptr_usize((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_caa5::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_caa5::max_load_factor((*this).this_)
                {
                    __hash_table_caa5::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_caa5::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_caa5::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_caa5::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0fca::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_92e5::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_ccda::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_92e5::__ptr(unique_ptr_ccda::get(&raw const h) as *mut __hash_node_base_92e5);
                    // fix up __bucket_list_
                    *unique_ptr_0fca::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_ccda::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0fca::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_92e5::__hash((*unique_ptr_ccda::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_92e5::__ptr(
                            unique_ptr_ccda::get(&raw const h) as *mut __hash_node_base_92e5
                        );
                    }
                } else {
                    (*unique_ptr_ccda::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_ccda::get(&raw const h) as *mut __hash_node_base_92e5;
                }
                nd = unique_ptr_ccda::release(&raw mut h) as *mut __hash_node_base_92e5;
                // increment size
                let p_2 = __hash_table_caa5::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_7c13::new_d66c(__hash_iterator_e2d2::new(nd), inserted)
    }
}

impl __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Value,
        __args2: *mut __Cr_pair_const_Value_ptr_usize_4884e,
    ) -> pair_2f16 {
        let hash: usize = (*__hash_table_179b::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_179b::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_8b6f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_b264::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_8b6f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_8b6f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_8b6f::__hash(nd) == hash
                            && (*__hash_table_179b::key_eq((*this).this_))
                                .call(*__hash_node_0f90::__get_value(__hash_node_base_8b6f::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_179b::__construct_node_hash_pair_const_Value_ptr_usize((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_179b::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_179b::max_load_factor((*this).this_)
                {
                    __hash_table_179b::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_179b::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_179b::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_179b::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_b264::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_8b6f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_91e8::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_8b6f::__ptr(unique_ptr_91e8::get(&raw const h) as *mut __hash_node_base_8b6f);
                    // fix up __bucket_list_
                    *unique_ptr_b264::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_91e8::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b264::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_8b6f::__hash((*unique_ptr_91e8::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_8b6f::__ptr(
                            unique_ptr_91e8::get(&raw const h) as *mut __hash_node_base_8b6f
                        );
                    }
                } else {
                    (*unique_ptr_91e8::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_91e8::get(&raw const h) as *mut __hash_node_base_8b6f;
                }
                nd = unique_ptr_91e8::release(&raw mut h) as *mut __hash_node_base_8b6f;
                // increment size
                let p_2 = __hash_table_179b::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2f16::new_762b(__hash_iterator_6f78::new(nd), inserted)
    }
}

impl __hash_table_29a1___emplace_unique_e4f5_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_35fc {
        let hash: usize = (*__hash_table_29a1::__Cr_hash_function_6e65d((*this).this_)).call(__key);
        let mut bc = __hash_table_29a1::__Cr_bucket_count_const_636f8((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_5ed9>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_5ed9::__Cr___hash_const_5c0fb(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_5ed9::__Cr___hash_const_5c0fb(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_5ed9::__Cr___hash_const_5c0fb(nd) == hash
                            && (*__hash_table_29a1::__Cr_key_eq_d4cc3((*this).this_)).call(
                                __hash_node_0dda::__Cr___get_value_d6bb3(__hash_node_base_5ed9::__Cr___upcast_ddc68(
                                    nd,
                                )),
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
                    __hash_table_29a1::__construct_node_hash_39ef((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_29a1::__Cr_size_ccab5((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_29a1::__Cr_max_load_factor_0f182((*this).this_)
                {
                    __hash_table_29a1::__Cr___rehash_unique_usize_09442(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_29a1::__Cr_size_ccab5((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_29a1::__Cr_max_load_factor_0f182((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_29a1::__Cr_bucket_count_const_636f8((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_5ed9::__Cr___ptr_faef9(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_1e5d::__Cr_op_arrow_const_45921(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_5ed9::__Cr___ptr_faef9(unique_ptr_1e5d::__Cr_get_const_3b840(
                        &raw const h,
                    )
                        as *mut __hash_node_base_5ed9);
                    // fix up __bucket_list_
                    *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_1e5d::__Cr_op_arrow_const_45921(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_5ed9::__Cr___hash_const_5c0fb(
                                    (*unique_ptr_1e5d::__Cr_op_arrow_const_45921(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_5ed9::__Cr___ptr_faef9(
                            unique_ptr_1e5d::__Cr_get_const_3b840(&raw const h) as *mut __hash_node_base_5ed9,
                        );
                    }
                } else {
                    (*unique_ptr_1e5d::__Cr_op_arrow_const_45921(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_1e5d::__Cr_get_const_3b840(&raw const h) as *mut __hash_node_base_5ed9;
                }
                nd = unique_ptr_1e5d::__Cr_release_e2b38(&raw mut h) as *mut __hash_node_base_5ed9;
                // increment size
                let p_1 = __hash_table_29a1::__Cr_size_ccab5((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_35fc::new_1a4f(__hash_iterator_8302::__Cr_new___hash_node_base_5ed9_ptr_5bdc9(nd), inserted)
    }
}

impl __hash_table_5d2b___emplace_unique_3f14_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_d8d9 {
        let hash: usize = (*__hash_table_5d2b::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_5d2b::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_0385>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_2608::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_0385::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_0385::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_0385::__hash(nd) == hash
                            && (*__hash_table_5d2b::key_eq((*this).this_))
                                .call(__hash_node_8859::__get_value(__hash_node_base_0385::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_5d2b::__construct_node_hash_64ad((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_5d2b::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_5d2b::max_load_factor((*this).this_)
                {
                    __hash_table_5d2b::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_5d2b::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_5d2b::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_5d2b::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_2608::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_0385::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_dba7::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_0385::__ptr(unique_ptr_dba7::get(&raw const h) as *mut __hash_node_base_0385);
                    // fix up __bucket_list_
                    *unique_ptr_2608::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_dba7::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_2608::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_0385::__hash((*unique_ptr_dba7::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_0385::__ptr(
                            unique_ptr_dba7::get(&raw const h) as *mut __hash_node_base_0385
                        );
                    }
                } else {
                    (*unique_ptr_dba7::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_dba7::get(&raw const h) as *mut __hash_node_base_0385;
                }
                nd = unique_ptr_dba7::release(&raw mut h) as *mut __hash_node_base_0385;
                // increment size
                let p_1 = __hash_table_5d2b::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d8d9::new_ced9(__hash_iterator_3747::new(nd), inserted)
    }
}

impl __hash_table_05a1___emplace_unique_bb12_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_06fa {
        let hash: usize = (*__hash_table_05a1::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_05a1::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_57c6>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_7e8e::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_57c6::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_57c6::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_57c6::__hash(nd) == hash
                            && (*__hash_table_05a1::key_eq((*this).this_))
                                .call(__hash_node_8139::__get_value(__hash_node_base_57c6::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_05a1::__construct_node_hash_2b5b((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_05a1::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_05a1::max_load_factor((*this).this_)
                {
                    __hash_table_05a1::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_05a1::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_05a1::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_05a1::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_7e8e::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_57c6::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b2ad::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_57c6::__ptr(unique_ptr_b2ad::get(&raw const h) as *mut __hash_node_base_57c6);
                    // fix up __bucket_list_
                    *unique_ptr_7e8e::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b2ad::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_7e8e::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_57c6::__hash((*unique_ptr_b2ad::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_57c6::__ptr(
                            unique_ptr_b2ad::get(&raw const h) as *mut __hash_node_base_57c6
                        );
                    }
                } else {
                    (*unique_ptr_b2ad::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b2ad::get(&raw const h) as *mut __hash_node_base_57c6;
                }
                nd = unique_ptr_b2ad::release(&raw mut h) as *mut __hash_node_base_57c6;
                // increment size
                let p_1 = __hash_table_05a1::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_06fa::new_b02d(__hash_iterator_d432::new(nd), inserted)
    }
}

impl __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *const pair_const_string_string) -> pair_9d8a {
        let hash: usize =
            (*__hash_table_67aa::__Cr_hash_function_b03b3((*this).this_)).__Cr_call_string_ref_const_aba0f(__key);
        let mut bc = __hash_table_67aa::__Cr_bucket_count_const_e19df((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_db03>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_db03::__Cr___hash_const_efe50(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_db03::__Cr___hash_const_efe50(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_db03::__Cr___hash_const_efe50(nd) == hash
                            && (*__hash_table_67aa::__Cr_key_eq_557a3((*this).this_))
                                .__Cr_call_pair_const_string_string_ref_string_ref_const_efb36(
                                    __hash_node_459f::__Cr___get_value_fb96a(
                                        __hash_node_base_db03::__Cr___upcast_0e025(nd),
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
                    __hash_table_67aa::__construct_node_hash_pair_const_string_string_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_67aa::__Cr_size_762ee((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_67aa::__Cr_max_load_factor_ed12a((*this).this_)
                {
                    __hash_table_67aa::__Cr___rehash_unique_usize_6b4d2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_67aa::__Cr_size_762ee((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_67aa::__Cr_max_load_factor_ed12a((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_67aa::__Cr_bucket_count_const_e19df((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_db03::__Cr___ptr_19bb7(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2c64::__Cr_op_arrow_const_6c05a(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_db03::__Cr___ptr_19bb7(unique_ptr_2c64::__Cr_get_const_22a0e(
                        &raw const h,
                    )
                        as *mut __hash_node_base_db03);
                    // fix up __bucket_list_
                    *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2c64::__Cr_op_arrow_const_6c05a(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_db03::__Cr___hash_const_efe50(
                                    (*unique_ptr_2c64::__Cr_op_arrow_const_6c05a(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_db03::__Cr___ptr_19bb7(
                            unique_ptr_2c64::__Cr_get_const_22a0e(&raw const h) as *mut __hash_node_base_db03,
                        );
                    }
                } else {
                    (*unique_ptr_2c64::__Cr_op_arrow_const_6c05a(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2c64::__Cr_get_const_22a0e(&raw const h) as *mut __hash_node_base_db03;
                }
                nd = unique_ptr_2c64::__Cr_release_cf2d0(&raw mut h) as *mut __hash_node_base_db03;
                // increment size
                let p_1 = __hash_table_67aa::__Cr_size_762ee((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9d8a::new_e4d4(__hash_iterator_0c20::__Cr_new___hash_node_base_db03_ptr_ff81f(nd), inserted)
    }
}

impl __hash_table_46de___emplace_unique_39e7_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_4b48 {
        let hash: usize = (*__hash_table_46de::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_46de::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1db0>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_1e64::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1db0::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_1db0::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1db0::__hash(nd) == hash
                            && (*__hash_table_46de::key_eq((*this).this_))
                                .call(__hash_node_d4ca::__get_value(__hash_node_base_1db0::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_46de::__construct_node_hash_b3b4((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_46de::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_46de::max_load_factor((*this).this_)
                {
                    __hash_table_46de::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_46de::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_46de::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_46de::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_1e64::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1db0::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2438::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1db0::__ptr(unique_ptr_2438::get(&raw const h) as *mut __hash_node_base_1db0);
                    // fix up __bucket_list_
                    *unique_ptr_1e64::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_2438::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_1e64::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_1db0::__hash((*unique_ptr_2438::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1db0::__ptr(
                            unique_ptr_2438::get(&raw const h) as *mut __hash_node_base_1db0
                        );
                    }
                } else {
                    (*unique_ptr_2438::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2438::get(&raw const h) as *mut __hash_node_base_1db0;
                }
                nd = unique_ptr_2438::release(&raw mut h) as *mut __hash_node_base_1db0;
                // increment size
                let p_1 = __hash_table_46de::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_4b48::new_df30(__hash_iterator_8e6d::new(nd), inserted)
    }
}

impl __hash_table_9907___emplace_unique_43a4_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_d049 {
        let hash: usize =
            (*__hash_table_9907::__Cr_hash_function_92675((*this).this_)).__Cr_call_string_ref_const_a60fd(__key);
        let mut bc = __hash_table_9907::__Cr_bucket_count_const_2f83d((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_5e66>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_5e66::__Cr___hash_const_720d1(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_5e66::__Cr___hash_const_720d1(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_5e66::__Cr___hash_const_720d1(nd) == hash
                            && (*__hash_table_9907::__Cr_key_eq_2badc((*this).this_))
                                .__Cr_call_pair_const_string_usize_ref_string_ref_const_696c0(
                                    __hash_node_5ff8::__Cr___get_value_9f38e(
                                        __hash_node_base_5e66::__Cr___upcast_8afe1(nd),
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
                    __hash_table_9907::__construct_node_hash_ab28((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_9907::__Cr_size_6e912((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9907::__Cr_max_load_factor_af0f7((*this).this_)
                {
                    __hash_table_9907::__Cr___rehash_unique_usize_db7ce(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_9907::__Cr_size_6e912((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9907::__Cr_max_load_factor_af0f7((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9907::__Cr_bucket_count_const_2f83d((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_5e66::__Cr___ptr_f90b4(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_297a::__Cr_op_arrow_const_17dd9(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_5e66::__Cr___ptr_f90b4(unique_ptr_297a::__Cr_get_const_cb560(
                        &raw const h,
                    )
                        as *mut __hash_node_base_5e66);
                    // fix up __bucket_list_
                    *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_297a::__Cr_op_arrow_const_17dd9(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_5e66::__Cr___hash_const_720d1(
                                    (*unique_ptr_297a::__Cr_op_arrow_const_17dd9(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_5e66::__Cr___ptr_f90b4(
                            unique_ptr_297a::__Cr_get_const_cb560(&raw const h) as *mut __hash_node_base_5e66,
                        );
                    }
                } else {
                    (*unique_ptr_297a::__Cr_op_arrow_const_17dd9(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_297a::__Cr_get_const_cb560(&raw const h) as *mut __hash_node_base_5e66;
                }
                nd = unique_ptr_297a::__Cr_release_4394e(&raw mut h) as *mut __hash_node_base_5e66;
                // increment size
                let p_1 = __hash_table_9907::__Cr_size_6e912((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d049::new_2545(__hash_iterator_0631::__Cr_new___hash_node_base_5e66_ptr_937eb(nd), inserted)
    }
}

impl __hash_table_5868___emplace_unique_c034_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const vector_const_Type_ptr,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_vector_const_Type_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_d459 {
        let hash: usize = (*__hash_table_5868::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_5868::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_b6af>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_2209::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_b6af::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_b6af::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_b6af::__hash(nd) == hash
                            && (*__hash_table_5868::key_eq((*this).this_))
                                .call(__hash_node_57fd::__get_value(__hash_node_base_b6af::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_5868::__construct_node_hash_ce2a((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_5868::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_5868::max_load_factor((*this).this_)
                {
                    __hash_table_5868::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_5868::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_5868::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_5868::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_2209::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_b6af::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_5458::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_b6af::__ptr(unique_ptr_5458::get(&raw const h) as *mut __hash_node_base_b6af);
                    // fix up __bucket_list_
                    *unique_ptr_2209::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_5458::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_2209::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_b6af::__hash((*unique_ptr_5458::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_b6af::__ptr(
                            unique_ptr_5458::get(&raw const h) as *mut __hash_node_base_b6af
                        );
                    }
                } else {
                    (*unique_ptr_5458::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_5458::get(&raw const h) as *mut __hash_node_base_b6af;
                }
                nd = unique_ptr_5458::release(&raw mut h) as *mut __hash_node_base_b6af;
                // increment size
                let p_1 = __hash_table_5868::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_d459::new_11fe(__hash_iterator_fd2b::new(nd), inserted)
    }
}

impl __hash_table_251f___emplace_unique_b820_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const vector_const_Type_ptr,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_vector_const_Type_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_2246 {
        let hash: usize = (*__hash_table_251f::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_251f::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_c57a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_8d79::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_c57a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_c57a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_c57a::__hash(nd) == hash
                            && (*__hash_table_251f::key_eq((*this).this_))
                                .call(__hash_node_0906::__get_value(__hash_node_base_c57a::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_251f::__construct_node_hash_2d50((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_251f::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_251f::max_load_factor((*this).this_)
                {
                    __hash_table_251f::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_251f::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_251f::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_251f::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_8d79::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_c57a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_48ba::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_c57a::__ptr(unique_ptr_48ba::get(&raw const h) as *mut __hash_node_base_c57a);
                    // fix up __bucket_list_
                    *unique_ptr_8d79::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_48ba::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_8d79::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_c57a::__hash((*unique_ptr_48ba::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_c57a::__ptr(
                            unique_ptr_48ba::get(&raw const h) as *mut __hash_node_base_c57a
                        );
                    }
                } else {
                    (*unique_ptr_48ba::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_48ba::get(&raw const h) as *mut __hash_node_base_c57a;
                }
                nd = unique_ptr_48ba::release(&raw mut h) as *mut __hash_node_base_c57a;
                // increment size
                let p_1 = __hash_table_251f::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_2246::new_ff04(__hash_iterator_315b::new(nd), inserted)
    }
}

impl __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *mut pair_usize_usize) -> pair_e9ac {
        let hash: usize =
            (*__hash_table_c4d3::__Cr_hash_function_3634e((*this).this_)).__Cr_call_usize_ref_const_f9895(*__key);
        let mut bc = __hash_table_c4d3::__Cr_bucket_count_const_201b8((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_9383>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_9383::__Cr___hash_const_994b3(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_9383::__Cr___hash_const_994b3(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_9383::__Cr___hash_const_994b3(nd) == hash
                            && (*__hash_table_c4d3::__Cr_key_eq_5646c((*this).this_))
                                .__Cr_call_pair_const_usize_usize_ref_usize_ref_const_cf95f(
                                    *__hash_node_9506::__Cr___get_value_cd274(
                                        __hash_node_base_9383::__Cr___upcast_3763e(nd),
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
                let mut h = __hash_table_c4d3::__construct_node_hash_pair_usize_usize((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_c4d3::__Cr_size_b8f79((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_c4d3::__Cr_max_load_factor_43e15((*this).this_)
                {
                    __hash_table_c4d3::__Cr___rehash_unique_usize_b7141(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_c4d3::__Cr_size_b8f79((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_c4d3::__Cr_max_load_factor_43e15((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_c4d3::__Cr_bucket_count_const_201b8((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_9383::__Cr___ptr_60050(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_ab0b::__Cr_op_arrow_const_de336(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_9383::__Cr___ptr_60050(unique_ptr_ab0b::__Cr_get_const_1b69a(
                        &raw const h,
                    )
                        as *mut __hash_node_base_9383);
                    // fix up __bucket_list_
                    *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_ab0b::__Cr_op_arrow_const_de336(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_9383::__Cr___hash_const_994b3(
                                    (*unique_ptr_ab0b::__Cr_op_arrow_const_de336(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_9383::__Cr___ptr_60050(
                            unique_ptr_ab0b::__Cr_get_const_1b69a(&raw const h) as *mut __hash_node_base_9383,
                        );
                    }
                } else {
                    (*unique_ptr_ab0b::__Cr_op_arrow_const_de336(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_ab0b::__Cr_get_const_1b69a(&raw const h) as *mut __hash_node_base_9383;
                }
                nd = unique_ptr_ab0b::__Cr_release_e2b7c(&raw mut h) as *mut __hash_node_base_9383;
                // increment size
                let p_2 = __hash_table_c4d3::__Cr_size_b8f79((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e9ac::new_eb1a(__hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_d2f99(nd), inserted)
    }
}

impl __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut Callable,
        __args2: *mut pair_Callable_ptr_usize,
    ) -> pair_00ca {
        let hash: usize = (*__hash_table_4eec::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_4eec::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_f157>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_19e2::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_f157::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_f157::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_f157::__hash(nd) == hash
                            && (*__hash_table_4eec::key_eq((*this).this_))
                                .call(*__hash_node_30c1::__get_value(__hash_node_base_f157::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_4eec::__construct_node_hash_pair_Callable_ptr_usize((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_4eec::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_4eec::max_load_factor((*this).this_)
                {
                    __hash_table_4eec::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_4eec::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_4eec::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_4eec::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_19e2::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_f157::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_479e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_f157::__ptr(unique_ptr_479e::get(&raw const h) as *mut __hash_node_base_f157);
                    // fix up __bucket_list_
                    *unique_ptr_19e2::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_479e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_19e2::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_f157::__hash((*unique_ptr_479e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_f157::__ptr(
                            unique_ptr_479e::get(&raw const h) as *mut __hash_node_base_f157
                        );
                    }
                } else {
                    (*unique_ptr_479e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_479e::get(&raw const h) as *mut __hash_node_base_f157;
                }
                nd = unique_ptr_479e::release(&raw mut h) as *mut __hash_node_base_f157;
                // increment size
                let p_2 = __hash_table_4eec::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_00ca::new_623c(__hash_iterator_95b4::new(nd), inserted)
    }
}

impl __hash_table_string_e946___emplace_unique_string_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *const string) -> pair_737e {
        let hash: usize = (*(__hash_table_string_e946::__Cr_hash_function_2d41f((*this).this_)
            as *const __string_hash_i8_allocator_i8))
            .call(__key);
        let mut bc = __hash_table_string_e946::__Cr_bucket_count_const_17068((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(nd) == hash
                            && (*__hash_table_string_e946::__Cr_key_eq_e42bc((*this).this_))
                                .__Cr_call_string_ref_string_ref_const_42fcf(
                                    __hash_node_string_void_ptr::__Cr___get_value_0152b(
                                        __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_7abf0(nd),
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
                let mut h = __hash_table_string_e946::__Cr___construct_node_hash_string_ref_usize_string_ref_1855_b6c98(
                    (*this).this_,
                    hash,
                    __args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_string_e946::__Cr_size_d31e8((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_string_e946::__Cr_max_load_factor_83ae2((*this).this_)
                {
                    __hash_table_string_e946::__Cr___rehash_unique_usize_14f98(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_string_e946::__Cr_size_d31e8((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_string_e946::__Cr_max_load_factor_83ae2((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_string_e946::__Cr_bucket_count_const_17068((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_7467e(
                        &raw mut (*(*this).this_).__first_node_,
                    );
                    (*unique_ptr_3daf::__Cr_op_arrow_const_ce268(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_7467e(
                        unique_ptr_3daf::__Cr_get_const_951ff(&raw const h)
                            as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_3daf::__Cr_op_arrow_const_ce268(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(
                                    (*unique_ptr_3daf::__Cr_op_arrow_const_ce268(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_7467e(
                            unique_ptr_3daf::__Cr_get_const_951ff(&raw const h)
                                as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_3daf::__Cr_op_arrow_const_ce268(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_3daf::__Cr_get_const_951ff(&raw const h)
                        as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                }
                nd = unique_ptr_3daf::__Cr_release_8fcc3(&raw mut h)
                    as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                // increment size
                let p_1 = __hash_table_string_e946::__Cr_size_d31e8((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_737e::new_dccb(__hash_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_e53cd(nd), inserted)
    }
}

impl __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut Block, __args2: *const *mut Block) -> pair_594f {
        let hash: usize = (*__hash_table_Block_ptr_6073::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_Block_ptr_6073::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_9947>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_a298::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_9947::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_9947::__hash(nd) == hash
                            && (*__hash_table_Block_ptr_6073::key_eq((*this).this_)).call(
                                *__hash_node_Block_ptr_void_ptr::__get_value(__hash_node_base_9947::__upcast(nd)),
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
                    __hash_table_Block_ptr_6073::__construct_node_hash_Block_ptr_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_Block_ptr_6073::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_Block_ptr_6073::max_load_factor((*this).this_)
                {
                    __hash_table_Block_ptr_6073::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_Block_ptr_6073::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_Block_ptr_6073::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_Block_ptr_6073::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_a298::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_9947::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_e2be::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_9947::__ptr(unique_ptr_e2be::get(&raw const h) as *mut __hash_node_base_9947);
                    // fix up __bucket_list_
                    *unique_ptr_a298::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_e2be::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_a298::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_9947::__hash((*unique_ptr_e2be::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_9947::__ptr(
                            unique_ptr_e2be::get(&raw const h) as *mut __hash_node_base_9947
                        );
                    }
                } else {
                    (*unique_ptr_e2be::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_e2be::get(&raw const h) as *mut __hash_node_base_9947;
                }
                nd = unique_ptr_e2be::release(&raw mut h) as *mut __hash_node_base_9947;
                // increment size
                let p_2 = __hash_table_Block_ptr_6073::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_594f::new_ad2a(__hash_iterator_c822::new(nd), inserted)
    }
}

impl __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const BuiltinPointerType,
        __args2: *mut BuiltinPointerType,
    ) -> pair_98b4 {
        let hash: usize = (*__hash_table_d3ae::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_d3ae::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_889a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_978a::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_889a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_889a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_889a::__hash(nd) == hash
                            && (*__hash_table_d3ae::key_eq((*this).this_)).call(
                                __hash_node_BuiltinPointerType_void_ptr::__get_value(__hash_node_base_889a::__upcast(
                                    nd,
                                )),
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
                let mut h = __hash_table_d3ae::__construct_node_hash_BuiltinPointerType((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_d3ae::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_d3ae::max_load_factor((*this).this_)
                {
                    __hash_table_d3ae::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_d3ae::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_d3ae::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_d3ae::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_978a::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_889a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c8ee::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_889a::__ptr(unique_ptr_c8ee::get(&raw const h) as *mut __hash_node_base_889a);
                    // fix up __bucket_list_
                    *unique_ptr_978a::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_c8ee::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_978a::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_889a::__hash((*unique_ptr_c8ee::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_889a::__ptr(
                            unique_ptr_c8ee::get(&raw const h) as *mut __hash_node_base_889a
                        );
                    }
                } else {
                    (*unique_ptr_c8ee::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c8ee::get(&raw const h) as *mut __hash_node_base_889a;
                }
                nd = unique_ptr_c8ee::release(&raw mut h) as *mut __hash_node_base_889a;
                // increment size
                let p_1 = __hash_table_d3ae::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_98b4::new_b7e2(__hash_iterator_ffa9::new(nd), inserted)
    }
}

impl __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const UnionType, __args2: *mut UnionType) -> pair_3795 {
        let hash: usize = (*__hash_table_UnionType_132e::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_UnionType_132e::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_d60a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                nd = *unique_ptr_cf93::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_d60a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_d60a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_d60a::__hash(nd) == hash
                            && (*__hash_table_UnionType_132e::key_eq((*this).this_)).call(
                                __hash_node_UnionType_void_ptr::__get_value(__hash_node_base_d60a::__upcast(nd)),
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
                let mut h = __hash_table_UnionType_132e::__construct_node_hash_UnionType((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_UnionType_132e::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_UnionType_132e::max_load_factor((*this).this_)
                {
                    __hash_table_UnionType_132e::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_9e0d9(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_15235(
                                (*__hash_table_UnionType_132e::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_UnionType_132e::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_UnionType_132e::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_cf93::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_d60a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_8f75::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_d60a::__ptr(unique_ptr_8f75::get(&raw const h) as *mut __hash_node_base_d60a);
                    // fix up __bucket_list_
                    *unique_ptr_cf93::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_8f75::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_cf93::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_50bfb(
                                __hash_node_base_d60a::__hash((*unique_ptr_8f75::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_d60a::__ptr(
                            unique_ptr_8f75::get(&raw const h) as *mut __hash_node_base_d60a
                        );
                    }
                } else {
                    (*unique_ptr_8f75::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_8f75::get(&raw const h) as *mut __hash_node_base_d60a;
                }
                nd = unique_ptr_8f75::release(&raw mut h) as *mut __hash_node_base_d60a;
                // increment size
                let p_1 = __hash_table_UnionType_132e::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_3795::new_9cd1(__hash_iterator_0065::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_Block_ptr_6073___emplace_unique_Block_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_Block_ptr_6073,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9907___emplace_unique_43a4_Lambda_841 {
    pub this_: *mut __hash_table_9907,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_string_e946___emplace_unique_string_ref_Lambda_841 {
    pub this_: *mut __hash_table_string_e946,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_5d2b___emplace_unique_3f14_Lambda_841 {
    pub this_: *mut __hash_table_5d2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3___emplace_unique_pair_usize_usize_Lambda_841 {
    pub this_: *mut __hash_table_c4d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_5868___emplace_unique_c034_Lambda_841 {
    pub this_: *mut __hash_table_5868,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9e14___emplace_unique_038b_Lambda_841 {
    pub this_: *mut __hash_table_9e14,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9e14___emplace_unique_1449_Lambda_841 {
    pub this_: *mut __hash_table_9e14,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d359___emplace_unique_pair_const_Declarable_ptr_usize_Lambda_841 {
    pub this_: *mut __hash_table_d359,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_46de___emplace_unique_39e7_Lambda_841 {
    pub this_: *mut __hash_table_46de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_29a1___emplace_unique_e4f5_Lambda_841 {
    pub this_: *mut __hash_table_29a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6a05___emplace_unique_const_ClassType_ptr_Lambda_841 {
    pub this_: *mut __hash_table_6a05,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_caa5___emplace_unique_pair_const_Field_ptr_usize_Lambda_841 {
    pub this_: *mut __hash_table_caa5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_adc8___emplace_unique_4f94_Lambda_841 {
    pub this_: *mut __hash_table_adc8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_05a1___emplace_unique_bb12_Lambda_841 {
    pub this_: *mut __hash_table_05a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_251f___emplace_unique_b820_Lambda_841 {
    pub this_: *mut __hash_table_251f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4eec___emplace_unique_pair_Callable_ptr_usize_Lambda_841 {
    pub this_: *mut __hash_table_4eec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_UnionType_132e___emplace_unique_UnionType_Lambda_841 {
    pub this_: *mut __hash_table_UnionType_132e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_67aa___emplace_unique_pair_const_string_string_ref_Lambda_841 {
    pub this_: *mut __hash_table_67aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_const_Macro_ptr_58cf___emplace_unique_Macro_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_const_Macro_ptr_58cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d3ae___emplace_unique_BuiltinPointerType_Lambda_841 {
    pub this_: *mut __hash_table_d3ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_179b___emplace_unique_pair_const_Value_ptr_usize_Lambda_841 {
    pub this_: *mut __hash_table_179b,
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_09442(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_c7d44(this, __n);
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_6b4d2(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_94c3d(this, __n);
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_db7ce(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_90553(this, __n);
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_b7141(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_71c6c(this, __n);
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_14f98(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_1ee26(this, __n);
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_5c97::size_const(unique_ptr_2d5b::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_f83b::size_const(unique_ptr_a39c::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_e918::size_const(unique_ptr_c88e::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_f992::size_const(unique_ptr_a451::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_f97e::size_const(unique_ptr_3f40::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_d691::size_const(unique_ptr_0fca::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_08a7::size_const(unique_ptr_b264::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_636f8(this: *const Self) -> usize {
        __bucket_list_deallocator_a69a::__Cr_size_const_aedab(unique_ptr_6821::__Cr_get_deleter_const_7c1e9(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_8342::size_const(unique_ptr_2608::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_08ef::size_const(unique_ptr_7e8e::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_e19df(this: *const Self) -> usize {
        __bucket_list_deallocator_fb24::__Cr_size_const_f9bb2(unique_ptr_d3c8::__Cr_get_deleter_const_9af41(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_290e::size_const(unique_ptr_1e64::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_2f83d(this: *const Self) -> usize {
        __bucket_list_deallocator_b6cf::__Cr_size_const_ec82b(unique_ptr_ff13::__Cr_get_deleter_const_aa1ba(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_b756::size_const(unique_ptr_2209::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_84da::size_const(unique_ptr_8d79::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_201b8(this: *const Self) -> usize {
        __bucket_list_deallocator_6f60::__Cr_size_const_81bc4(unique_ptr_4f2c::__Cr_get_deleter_const_cbffe(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_191f::size_const(unique_ptr_19e2::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_17068(this: *const Self) -> usize {
        __bucket_list_deallocator_0095::__Cr_size_const_71c70(unique_ptr_f517::__Cr_get_deleter_const_fe4af(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_5c5e::size_const(unique_ptr_a298::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_b79c::size_const(unique_ptr_978a::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_e3e5::size_const(unique_ptr_cf93::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_const_ClassType_ptr_void_ptr) {
        let alloc_: *mut allocator_5322 = Self::__node_alloc(this);
        allocator_traits_46d2::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_const_Macro_ptr_void_ptr) {
        let alloc_: *mut allocator_aeae = Self::__node_alloc(this);
        allocator_traits_e50a::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_2dd3) {
        let alloc_: *mut allocator_fa56 = Self::__node_alloc(this);
        allocator_traits_fcf9::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_3120) {
        let alloc_: *mut allocator_9ae8 = Self::__node_alloc(this);
        allocator_traits_4491::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_f7c6) {
        let alloc_: *mut allocator_5d46 = Self::__node_alloc(this);
        allocator_traits_73ed::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_95e2 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_ed6e) {
        let alloc_: *mut allocator_8ea8 = Self::__node_alloc(this);
        allocator_traits_c09b::destroy_0449(*alloc_, __hash_node_ed6e::__get_value(__nd));
        __destroy_at_cd75(__to_address_98ab(__nd));
        allocator_traits_c09b::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_0053) {
        let alloc_: *mut allocator_4e65 = Self::__node_alloc(this);
        allocator_traits_f8bd::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_0f90) {
        let alloc_: *mut allocator_a5f0 = Self::__node_alloc(this);
        allocator_traits_1cd9::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_0dda) {
        let alloc_: *mut allocator_a10f = Self::__Cr___node_alloc_87a35(this);
        allocator_traits_342b::destroy_pair_const_string_bool_0(
            *alloc_,
            __hash_node_0dda::__Cr___get_value_d6bb3(__nd),
        );
        __destroy_at_2a9c(__to_address_e4db(__nd));
        allocator_traits_342b::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_8859) {
        let alloc_: *mut allocator_617b = Self::__node_alloc(this);
        allocator_traits_06d9::destroy_693e(*alloc_, __hash_node_8859::__get_value(__nd));
        __destroy_at_e3b5(__to_address_6589(__nd));
        allocator_traits_06d9::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_8139) {
        let alloc_: *mut allocator_e4eb = Self::__node_alloc(this);
        allocator_traits_3401::destroy_ce09(*alloc_, __hash_node_8139::__get_value(__nd));
        __destroy_at_2c4c(__to_address_42b8(__nd));
        allocator_traits_3401::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_d4ca) {
        let alloc_: *mut allocator_d05e = Self::__node_alloc(this);
        allocator_traits_cdeb::destroy_bb72(*alloc_, __hash_node_d4ca::__get_value(__nd));
        __destroy_at_fae8(__to_address_e6c7(__nd));
        allocator_traits_cdeb::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_5ff8_ptr_f31c3(this: *mut Self, __nd: *mut __hash_node_5ff8) {
        let alloc_: *mut allocator_9476 = Self::__Cr___node_alloc_9a58b(this);
        allocator_traits_77e5::__Cr_destroy_pair_const_string_usize_0_allocator_9476_ref_pair_const_string_usize_ptr__9cd46(*alloc_, __hash_node_5ff8::__Cr___get_value_9f38e(__nd));
        __destroy_at_2d5b(__to_address_bc8e(__nd));
        allocator_traits_77e5::__Cr_deallocate_allocator_9476_ref___hash_node_5ff8_ptr_usize_4b766(alloc_, __nd, 1);
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_57fd) {
        let alloc_: *mut allocator_cab2 = Self::__node_alloc(this);
        allocator_traits_c460::destroy_a6c3(*alloc_, __hash_node_57fd::__get_value(__nd));
        __destroy_at_db93(__to_address_9021(__nd));
        allocator_traits_c460::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_0906) {
        let alloc_: *mut allocator_4602 = Self::__node_alloc(this);
        allocator_traits_941a::destroy_eb64(*alloc_, __hash_node_0906::__get_value(__nd));
        __destroy_at_b309(__to_address_74e2(__nd));
        allocator_traits_941a::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_30c1) {
        let alloc_: *mut allocator_9344 = Self::__node_alloc(this);
        allocator_traits_ceed::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_Block_ptr_void_ptr) {
        let alloc_: *mut allocator___hash_node_Block_ptr_void_ptr = Self::__node_alloc(this);
        allocator_traits_8ed2::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_BuiltinPointerType_void_ptr) {
        let alloc_: *mut allocator_9202 = Self::__node_alloc(this);
        allocator_traits_cd13::destroy_BuiltinPointerType_0(
            *alloc_,
            __hash_node_BuiltinPointerType_void_ptr::__get_value(__nd),
        );
        __destroy_at_9570(__to_address_f512(__nd));
        allocator_traits_cd13::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_UnionType_void_ptr) {
        let alloc_: *mut allocator___hash_node_UnionType_void_ptr = Self::__node_alloc(this);
        allocator_traits_3276::destroy_UnionType_0(*alloc_, __hash_node_UnionType_void_ptr::__get_value(__nd));
        __destroy_at___hash_node_UnionType_void_ptr(__to_address___hash_node_UnionType_void_ptr(__nd));
        allocator_traits_3276::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_e817) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_e817::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_6e6e) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_6e6e::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_deba) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_deba::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_afdb) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_afdb::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_3f9f) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_3f9f::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_95e2 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_d0b8) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_d0b8::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_92e5) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_92e5::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_8b6f) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_8b6f::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_5ed9) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_5ed9::__Cr___upcast_ddc68(__np));
            __np = next;
        }
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_0385) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_0385::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_57c6) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_57c6::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_1db0) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_1db0::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_5e66_ptr_1b92b(
        this: *mut Self,
        mut __np: *mut __hash_node_base_5e66,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_5ff8_ptr_f31c3(
                this,
                __hash_node_base_5e66::__Cr___upcast_8afe1(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_b6af) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_b6af::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_c57a) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_c57a::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_f157) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_f157::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_9947) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_9947::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_889a) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_889a::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_d60a) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_d60a::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_6a05 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_2d5b::new_fddc(),
            __first_node_: __hash_node_base_e817::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_a39c::new_14b1(),
            __first_node_: __hash_node_base_6e6e::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_adc8 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_c88e::new_26f2(),
            __first_node_: __hash_node_base_deba::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_12fa::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_5ded::new();
        this
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_a451::new_078b(),
            __first_node_: __hash_node_base_afdb::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_de6b::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_bdea::new();
        this
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_3f40::new_3ec8(),
            __first_node_: __hash_node_base_3f9f::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_70f9::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_ea7d::new();
        this
    }
}

impl __hash_table_95e2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_6d15::new_d6a1(),
            __first_node_: __hash_node_base_d0b8::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_const_Field_ptr_1ba6::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_const_Field_ptr_e234::new();
        this
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_0fca::new_9bb7(),
            __first_node_: __hash_node_base_92e5::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_const_Field_ptr_3a25::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_const_Field_ptr_d8f8::new();
        this
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_b264::new_043e(),
            __first_node_: __hash_node_base_8b6f::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_const_Value_ptr_2b17::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_const_Value_ptr_fff4::new();
        this
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn __Cr_new_cbf1b() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_6821::new_227f(),
            __first_node_: __hash_node_base_5ed9::__Cr_new_21423(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_1461::__Cr_new_cbc9a();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_7c9c::__Cr_new_c45ab();
        this
    }
}

impl __hash_table_5d2b {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_2608::new_a3ff(),
            __first_node_: __hash_node_base_0385::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_1a24::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_0676::new();
        this
    }
}

impl __hash_table_05a1 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_7e8e::new_7e77(),
            __first_node_: __hash_node_base_57c6::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_f69d::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_b90f::new();
        this
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_new_ca757() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_d3c8::new_0fba(),
            __first_node_: __hash_node_base_db03::__Cr_new_05dd2(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_aebe::__Cr_new_05513();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_4cc3::__Cr_new_2fa92();
        this
    }
}

impl __hash_table_46de {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_1e64::new_e46e(),
            __first_node_: __hash_node_base_1db0::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_9f9b::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_7e8d::new();
        this
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_2209::new_2430(),
            __first_node_: __hash_node_base_b6af::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_f8db::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_3836::new();
        this
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_8d79::new_271b(),
            __first_node_: __hash_node_base_c57a::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_3f56::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_b715::new();
        this
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_new_e40bc() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_4f2c::new_139a(),
            __first_node_: __hash_node_base_9383::__Cr_new_603ec(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_usize_4400::__Cr_new_8b63b();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_usize_b1d6::__Cr_new_34a48();
        this
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_19e2::new_aa9b(),
            __first_node_: __hash_node_base_f157::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_Callable_ptr_2295::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_Callable_ptr_b6aa::new();
        this
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_new_1a87f() -> Self {
        Self {
            __bucket_list_: unique_ptr_f517::new_de64(),
            __first_node_: __hash_node_base___hash_node_string_void_ptr_ptr::__Cr_new_830b5(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_a298::new_83a1(),
            __first_node_: __hash_node_base_9947::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_d3ae {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_978a::new_8c8e(),
            __first_node_: __hash_node_base_889a::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_UnionType_132e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_cf93::new_a656(),
            __first_node_: __hash_node_base_d60a::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn new___unordered_map_hasher_string_3c4e_ref(
        __hf: *const __unordered_map_hasher_string_3c4e,
        __eql: *const __unordered_map_equal_string_e87e,
    ) -> Self {
        Self {
            __bucket_list_: unique_ptr_ff13::new_e72a(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator_b6cf::__Cr_new_2d2f9(),
            ),
            __first_node_: __hash_node_base_5e66::__Cr_new_659a3(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_d3ae {
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list_ = unique_ptr_978a::new(&raw mut (*__u).__bucket_list_);
        (*this).__first_node_ = (*__u).__first_node_;
        (*this).__size_ = (*__u).__size_;
        (*this).__max_load_factor_ = (*__u).__max_load_factor_;
        if *Self::size(this) > 0 {
            *unique_ptr_978a::op_index(
                &raw const (*this).__bucket_list_,
                __Cr___constrain_hash_usize_usize_50bfb(
                    __hash_node_base_889a::__hash((*this).__first_node_.__next_),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base_889a::__ptr(&raw mut (*this).__first_node_);
            (*__u).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base_889a>();
            *Self::size(__u) = 0;
        }
    }
}

impl __hash_table_UnionType_132e {
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list_ = unique_ptr_cf93::new(&raw mut (*__u).__bucket_list_);
        (*this).__first_node_ = (*__u).__first_node_;
        (*this).__size_ = (*__u).__size_;
        (*this).__max_load_factor_ = (*__u).__max_load_factor_;
        if *Self::size(this) > 0 {
            *unique_ptr_cf93::op_index(
                &raw const (*this).__bucket_list_,
                __Cr___constrain_hash_usize_usize_50bfb(
                    __hash_node_base_d60a::__hash((*this).__first_node_.__next_),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base_d60a::__ptr(&raw mut (*this).__first_node_);
            (*__u).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base_d60a>();
            *Self::size(__u) = 0;
        }
    }
}

impl __hash_table_6a05 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_2d5b::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_a39c::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_adc8 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_c88e::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_d359 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_a451::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_9e14 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_3f40::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_95e2 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_6d15::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_caa5 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_0fca::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_179b {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_b264::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_29a1 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_6821::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_5d2b {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_2608::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_05a1 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_7e8e::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_46de {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_1e64::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr_dtor_52833(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base_5e66_ptr_1b92b(this, (*this).__first_node_.__next_);
        unique_ptr_ff13::__Cr_dtor_2ddae(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_5868 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_2209::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_251f {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_8d79::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_4eec {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_19e2::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_a298::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_d3ae {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_978a::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_UnionType_132e {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_cf93::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_ee00 {
        __hash_iterator_ee00::new(std::ptr::null_mut::<__hash_node_base_6e6e>())
    }
}

impl __hash_table_d359 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_7c45 {
        __hash_iterator_7c45::new(std::ptr::null_mut::<__hash_node_base_afdb>())
    }
}

impl __hash_table_caa5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_e2d2 {
        __hash_iterator_e2d2::new(std::ptr::null_mut::<__hash_node_base_92e5>())
    }
}

impl __hash_table_179b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_6f78 {
        __hash_iterator_6f78::new(std::ptr::null_mut::<__hash_node_base_8b6f>())
    }
}

impl __hash_table_29a1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_8302 {
        __hash_iterator_8302::__Cr_new___hash_node_base_5ed9_ptr_5bdc9(std::ptr::null_mut::<__hash_node_base_5ed9>())
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr_end_0e209(this: *mut Self) -> __hash_iterator_0631 {
        __hash_iterator_0631::__Cr_new___hash_node_base_5e66_ptr_937eb(std::ptr::null_mut::<__hash_node_base_5e66>())
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_end_80e9b(this: *mut Self) -> __hash_iterator_3a45 {
        __hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_d2f99(std::ptr::null_mut::<__hash_node_base_9383>())
    }
}

impl __hash_table_4eec {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_95b4 {
        __hash_iterator_95b4::new(std::ptr::null_mut::<__hash_node_base_f157>())
    }
}

impl __hash_table_Block_ptr_6073 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_c822 {
        __hash_iterator_c822::new(std::ptr::null_mut::<__hash_node_base_9947>())
    }
}

impl __hash_table_9e14 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_78ab {
        __hash_const_iterator_78ab::new(std::ptr::null_mut::<__hash_node_base_3f9f>())
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_5cea {
        __hash_const_iterator_5cea::new(std::ptr::null_mut::<__hash_node_base_db03>())
    }
}

impl __hash_table_5868 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_e0e9 {
        __hash_const_iterator_e0e9::new(std::ptr::null_mut::<__hash_node_base_b6af>())
    }
}

impl __hash_table_251f {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_8e26 {
        __hash_const_iterator_8e26::new(std::ptr::null_mut::<__hash_node_base_c57a>())
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_end_const_2012e(this: *const Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_e5fe7(std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>())
    }
}

impl __hash_table_6a05 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_const_Macro_ptr_58cf {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_adc8 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_d359 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_9e14 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_caa5 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_179b {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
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
    pub unsafe fn __Cr___rehash_1_usize_1725_c7d44(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_636f8(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_5c8a6(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_ccab5(this) as f32 / *Self::__Cr_max_load_factor_0f182(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_ccab5(this) as f32 / *Self::__Cr_max_load_factor_0f182(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_5c8a6(this, __n);
            }
        }
    }
}

impl __hash_table_5d2b {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_05a1 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_67aa {
    pub unsafe fn __Cr___rehash_1_usize_1725_94c3d(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_e19df(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_01cf6(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_762ee(this) as f32 / *Self::__Cr_max_load_factor_ed12a(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_762ee(this) as f32 / *Self::__Cr_max_load_factor_ed12a(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_01cf6(this, __n);
            }
        }
    }
}

impl __hash_table_46de {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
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
    pub unsafe fn __Cr___rehash_1_usize_1725_90553(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_2f83d(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_043c0(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_6e912(this) as f32 / *Self::__Cr_max_load_factor_af0f7(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_6e912(this) as f32 / *Self::__Cr_max_load_factor_af0f7(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_043c0(this, __n);
            }
        }
    }
}

impl __hash_table_5868 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_251f {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr___rehash_1_usize_1725_71c6c(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_201b8(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_6bfcd(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_b8f79(this) as f32 / *Self::__Cr_max_load_factor_43e15(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_b8f79(this) as f32 / *Self::__Cr_max_load_factor_43e15(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_6bfcd(this, __n);
            }
        }
    }
}

impl __hash_table_4eec {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr___rehash_1_usize_1725_1ee26(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_17068(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_17d79(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_d31e8(this) as f32 / *Self::__Cr_max_load_factor_83ae2(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::__Cr_size_d31e8(this) as f32 / *Self::__Cr_max_load_factor_83ae2(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_17d79(this, __n);
            }
        }
    }
}

impl __hash_table_Block_ptr_6073 {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_d3ae {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_UnionType_132e {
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
            __n = __n.max(if __Cr___is_hash_power2_usize_9e0d9(bc) {
                __Cr___next_hash_pow2_usize_06013(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_15235(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_6a05 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_c9cb =
            __bucket_list_deallocator_5c97::__alloc(unique_ptr_2d5b::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_2d5b::reset_83ba(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_c849::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_e817>()
            },
        );
        *__bucket_list_deallocator_5c97::size(unique_ptr_2d5b::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_2d5b::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_e817>();
        }
        let mut pp = __hash_node_base_e817::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_e817::__hash(cp), __bucket_count);
        *unique_ptr_2d5b::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_e817::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_2d5b::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_2d5b::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_2d5b::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_2d5b::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_ca71 =
            __bucket_list_deallocator_f83b::__alloc(unique_ptr_a39c::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_a39c::reset_c3d6(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_9458::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_6e6e>()
            },
        );
        *__bucket_list_deallocator_f83b::size(unique_ptr_a39c::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_6e6e>();
        }
        let mut pp = __hash_node_base_6e6e::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(cp), __bucket_count);
        *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_adc8 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_a2f3 =
            __bucket_list_deallocator_e918::__alloc(unique_ptr_c88e::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_c88e::reset_1478(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_4d1f::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_deba>()
            },
        );
        *__bucket_list_deallocator_e918::size(unique_ptr_c88e::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_c88e::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_deba>();
        }
        let mut pp = __hash_node_base_deba::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_deba::__hash(cp), __bucket_count);
        *unique_ptr_c88e::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_deba::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_c88e::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_c88e::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_c88e::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_c88e::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_d359 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_f322 =
            __bucket_list_deallocator_f992::__alloc(unique_ptr_a451::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_a451::reset_78b6(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_cc9e::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_afdb>()
            },
        );
        *__bucket_list_deallocator_f992::size(unique_ptr_a451::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_afdb>();
        }
        let mut pp = __hash_node_base_afdb::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_afdb::__hash(cp), __bucket_count);
        *unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_afdb::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_9e14 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_fc92 =
            __bucket_list_deallocator_f97e::__alloc(unique_ptr_3f40::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_3f40::reset_da3b(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_e17f::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_3f9f>()
            },
        );
        *__bucket_list_deallocator_f97e::size(unique_ptr_3f40::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_3f9f>();
        }
        let mut pp = __hash_node_base_3f9f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_3f9f::__hash(cp), __bucket_count);
        *unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_3f9f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_caa5 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_6849 =
            __bucket_list_deallocator_d691::__alloc(unique_ptr_0fca::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_0fca::reset_86c7(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_dfb6::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_92e5>()
            },
        );
        *__bucket_list_deallocator_d691::size(unique_ptr_0fca::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_92e5>();
        }
        let mut pp = __hash_node_base_92e5::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_92e5::__hash(cp), __bucket_count);
        *unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_92e5::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_179b {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_f0b0 =
            __bucket_list_deallocator_08a7::__alloc(unique_ptr_b264::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_b264::reset_481d(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_3bac::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_8b6f>()
            },
        );
        *__bucket_list_deallocator_08a7::size(unique_ptr_b264::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_8b6f>();
        }
        let mut pp = __hash_node_base_8b6f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_8b6f::__hash(cp), __bucket_count);
        *unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_8b6f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_29a1 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_5c8a6(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_aecf = __bucket_list_deallocator_a69a::__Cr___alloc_37277(
            unique_ptr_6821::__Cr_get_deleter_4d814(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_6821::reset_db5f(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_c916::__Cr_allocate_allocator_aecf_ref_usize_e2a27(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_5ed9>()
            },
        );
        *__bucket_list_deallocator_a69a::__Cr_size_995d3(unique_ptr_6821::__Cr_get_deleter_4d814(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_5ed9>();
        }
        let mut pp = __hash_node_base_5ed9::__Cr___ptr_faef9(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_5ed9::__Cr___hash_const_5c0fb(cp), __bucket_count);
        *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(
                __hash_node_base_5ed9::__Cr___hash_const_5c0fb(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_5d2b {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_e981 =
            __bucket_list_deallocator_8342::__alloc(unique_ptr_2608::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_2608::reset_a450(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_3448::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_0385>()
            },
        );
        *__bucket_list_deallocator_8342::size(unique_ptr_2608::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_2608::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_0385>();
        }
        let mut pp = __hash_node_base_0385::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_0385::__hash(cp), __bucket_count);
        *unique_ptr_2608::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_0385::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_2608::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_2608::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_2608::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_2608::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_05a1 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_1d30 =
            __bucket_list_deallocator_08ef::__alloc(unique_ptr_7e8e::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_7e8e::reset_f26f(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_3326::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_57c6>()
            },
        );
        *__bucket_list_deallocator_08ef::size(unique_ptr_7e8e::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_7e8e::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_57c6>();
        }
        let mut pp = __hash_node_base_57c6::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_57c6::__hash(cp), __bucket_count);
        *unique_ptr_7e8e::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_57c6::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_7e8e::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_7e8e::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_7e8e::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_7e8e::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_67aa {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_01cf6(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_2c4f = __bucket_list_deallocator_fb24::__Cr___alloc_5c5fe(
            unique_ptr_d3c8::__Cr_get_deleter_5dbea(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_d3c8::reset_4fb0(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_30de::__Cr_allocate_allocator_2c4f_ref_usize_19f7b(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_db03>()
            },
        );
        *__bucket_list_deallocator_fb24::__Cr_size_d772c(unique_ptr_d3c8::__Cr_get_deleter_5dbea(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_db03>();
        }
        let mut pp = __hash_node_base_db03::__Cr___ptr_19bb7(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_db03::__Cr___hash_const_efe50(cp), __bucket_count);
        *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(
                __hash_node_base_db03::__Cr___hash_const_efe50(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_46de {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_ed76 =
            __bucket_list_deallocator_290e::__alloc(unique_ptr_1e64::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_1e64::reset_1694(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_09db::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_1db0>()
            },
        );
        *__bucket_list_deallocator_290e::size(unique_ptr_1e64::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_1e64::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_1db0>();
        }
        let mut pp = __hash_node_base_1db0::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_1db0::__hash(cp), __bucket_count);
        *unique_ptr_1e64::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_1db0::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_1e64::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_1e64::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_1e64::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_1e64::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_043c0(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_adf1 = __bucket_list_deallocator_b6cf::__Cr___alloc_e5dfd(
            unique_ptr_ff13::__Cr_get_deleter_d6264(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_ff13::reset_f305(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_7034::__Cr_allocate_allocator_adf1_ref_usize_0c4c1(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_5e66>()
            },
        );
        *__bucket_list_deallocator_b6cf::__Cr_size_7bf27(unique_ptr_ff13::__Cr_get_deleter_d6264(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_5e66>();
        }
        let mut pp = __hash_node_base_5e66::__Cr___ptr_f90b4(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_5e66::__Cr___hash_const_720d1(cp), __bucket_count);
        *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(
                __hash_node_base_5e66::__Cr___hash_const_720d1(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_5868 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_fe2a =
            __bucket_list_deallocator_b756::__alloc(unique_ptr_2209::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_2209::reset_c10b(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_e229::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_b6af>()
            },
        );
        *__bucket_list_deallocator_b756::size(unique_ptr_2209::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_b6af>();
        }
        let mut pp = __hash_node_base_b6af::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_b6af::__hash(cp), __bucket_count);
        *unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_b6af::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_251f {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_42b7 =
            __bucket_list_deallocator_84da::__alloc(unique_ptr_8d79::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_8d79::reset_c329(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_446c::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_c57a>()
            },
        );
        *__bucket_list_deallocator_84da::size(unique_ptr_8d79::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_c57a>();
        }
        let mut pp = __hash_node_base_c57a::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_c57a::__hash(cp), __bucket_count);
        *unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_c57a::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_6bfcd(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_a829 = __bucket_list_deallocator_6f60::__Cr___alloc_e485c(
            unique_ptr_4f2c::__Cr_get_deleter_5e713(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_4f2c::reset_82ba(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_a8ed::__Cr_allocate_allocator_a829_ref_usize_7801f(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_9383>()
            },
        );
        *__bucket_list_deallocator_6f60::__Cr_size_80ddc(unique_ptr_4f2c::__Cr_get_deleter_5e713(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_9383>();
        }
        let mut pp = __hash_node_base_9383::__Cr___ptr_60050(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9383::__Cr___hash_const_994b3(cp), __bucket_count);
        *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(
                __hash_node_base_9383::__Cr___hash_const_994b3(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_4eec {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_05f1 =
            __bucket_list_deallocator_191f::__alloc(unique_ptr_19e2::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_19e2::reset_5124(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_caf8::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_f157>()
            },
        );
        *__bucket_list_deallocator_191f::size(unique_ptr_19e2::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_f157>();
        }
        let mut pp = __hash_node_base_f157::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_f157::__hash(cp), __bucket_count);
        *unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_f157::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_17d79(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_3095 = __bucket_list_deallocator_0095::__Cr___alloc_3bc81(
            unique_ptr_f517::__Cr_get_deleter_db4d5(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_f517::reset_8c32(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_3d58::__Cr_allocate_allocator_3095_ref_usize_037e3(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>()
            },
        );
        *__bucket_list_deallocator_0095::__Cr_size_66655(unique_ptr_f517::__Cr_get_deleter_db4d5(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
        }
        let mut pp = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_7467e(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(
            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(cp),
            __bucket_count,
        );
        *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(
                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_b5c4 =
            __bucket_list_deallocator_5c5e::__alloc(unique_ptr_a298::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_a298::reset_c6b3(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_a1c7::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_9947>()
            },
        );
        *__bucket_list_deallocator_5c5e::size(unique_ptr_a298::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_9947>();
        }
        let mut pp = __hash_node_base_9947::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(cp), __bucket_count);
        *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_d3ae {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_2df5 =
            __bucket_list_deallocator_b79c::__alloc(unique_ptr_978a::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_978a::reset_b36e(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_214a::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_889a>()
            },
        );
        *__bucket_list_deallocator_b79c::size(unique_ptr_978a::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_978a::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_889a>();
        }
        let mut pp = __hash_node_base_889a::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_889a::__hash(cp), __bucket_count);
        *unique_ptr_978a::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_889a::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_978a::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_978a::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_978a::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_978a::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_UnionType_132e {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_16e1 =
            __bucket_list_deallocator_e3e5::__alloc(unique_ptr_cf93::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_cf93::reset_1752(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_ff93::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_d60a>()
            },
        );
        *__bucket_list_deallocator_e3e5::size(unique_ptr_cf93::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_cf93::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_d60a>();
        }
        let mut pp = __hash_node_base_d60a::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_d60a::__hash(cp), __bucket_count);
        *unique_ptr_cf93::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_d60a::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_cf93::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_cf93::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_cf93::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_cf93::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn find_const_Macro_ptr(this: *mut Self, __k: *const *const Macro) -> __hash_iterator_ee00 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_6e6e::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_6e6e::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node_const_Macro_ptr_void_ptr::__get_value(__hash_node_base_6e6e::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_ee00::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_d359 {
    pub unsafe fn find_const_Declarable_ptr(this: *mut Self, __k: *const *const Declarable) -> __hash_iterator_7c45 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_a451::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_afdb::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_afdb::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_afdb::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(*__hash_node_3120::__get_value(__hash_node_base_afdb::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_7c45::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_caa5 {
    pub unsafe fn find_const_Field_ptr(this: *mut Self, __k: *const *const Field) -> __hash_iterator_e2d2 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_0fca::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_92e5::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_92e5::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_92e5::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(*__hash_node_0053::__get_value(__hash_node_base_92e5::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_e2d2::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_179b {
    pub unsafe fn find_const_Value_ptr(this: *mut Self, __k: *const *const Value) -> __hash_iterator_6f78 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_b264::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_8b6f::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_8b6f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_8b6f::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(*__hash_node_0f90::__get_value(__hash_node_base_8b6f::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_6f78::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_29a1 {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_8302 {
        let bc = Self::__Cr_bucket_count_const_636f8(this);
        if bc != 0 && *Self::__Cr_size_ccab5(this) != 0 {
            let hash: usize = (*Self::__Cr_hash_function_6e65d(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_6821::__Cr_op_index_usize_const_4ba8f(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_5ed9::__Cr___hash_const_5c0fb(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base_5ed9::__Cr___hash_const_5c0fb(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_5ed9::__Cr___hash_const_5c0fb(nd) == hash
                        && (*Self::__Cr_key_eq_d4cc3(this)).call(
                            __hash_node_0dda::__Cr___get_value_d6bb3(__hash_node_base_5ed9::__Cr___upcast_ddc68(nd)),
                            __k,
                        )
                    {
                        return __hash_iterator_8302::__Cr_new___hash_node_base_5ed9_ptr_5bdc9(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr_find_string_string_ref_1792_438fc(this: *mut Self, __k: *const string) -> __hash_iterator_0631 {
        let bc = Self::__Cr_bucket_count_const_2f83d(this);
        if bc != 0 && *Self::__Cr_size_6e912(this) != 0 {
            let hash: usize = (*Self::__Cr_hash_function_92675(this)).__Cr_call_string_ref_const_a60fd(__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_ff13::__Cr_op_index_usize_const_98b38(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_5e66::__Cr___hash_const_720d1(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base_5e66::__Cr___hash_const_720d1(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_5e66::__Cr___hash_const_720d1(nd) == hash
                        && (*Self::__Cr_key_eq_2badc(this))
                            .__Cr_call_pair_const_string_usize_ref_string_ref_const_696c0(
                                __hash_node_5ff8::__Cr___get_value_9f38e(__hash_node_base_5e66::__Cr___upcast_8afe1(
                                    nd,
                                )),
                                __k,
                            )
                    {
                        return __hash_iterator_0631::__Cr_new___hash_node_base_5e66_ptr_937eb(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::__Cr_end_0e209(this)
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr_find_usize_usize_ref_1792_e3552(this: *mut Self, __k: *const usize) -> __hash_iterator_3a45 {
        let bc = Self::__Cr_bucket_count_const_201b8(this);
        if bc != 0 && *Self::__Cr_size_b8f79(this) != 0 {
            let hash: usize = (*Self::__Cr_hash_function_3634e(this)).__Cr_call_usize_ref_const_f9895(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_4f2c::__Cr_op_index_usize_const_f57c8(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_9383::__Cr___hash_const_994b3(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base_9383::__Cr___hash_const_994b3(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_9383::__Cr___hash_const_994b3(nd) == hash
                        && (*Self::__Cr_key_eq_5646c(this)).__Cr_call_pair_const_usize_usize_ref_usize_ref_const_cf95f(
                            *__hash_node_9506::__Cr___get_value_cd274(__hash_node_base_9383::__Cr___upcast_3763e(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_d2f99(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::__Cr_end_80e9b(this)
    }
}

impl __hash_table_4eec {
    pub unsafe fn find_Callable_ptr(this: *mut Self, __k: *const *mut Callable) -> __hash_iterator_95b4 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_19e2::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_f157::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_f157::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_f157::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(*__hash_node_30c1::__get_value(__hash_node_base_f157::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_95b4::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn find_Block_ptr(this: *mut Self, __k: *const *mut Block) -> __hash_iterator_c822 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_9947::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_9947::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node_Block_ptr_void_ptr::__get_value(__hash_node_base_9947::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_c822::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_9e14 {
    pub unsafe fn find_const_Expression_ptr(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_const_iterator_78ab {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_3f40::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_3f9f::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_3f9f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_3f9f::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(*__hash_node_f7c6::__get_value(__hash_node_base_3f9f::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator_78ab::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_67aa {
    pub unsafe fn find_string_const(this: *const Self, __k: *const string) -> __hash_const_iterator_5cea {
        let bc = Self::__Cr_bucket_count_const_e19df(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).__Cr_call_string_ref_const_aba0f(__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_77557(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_db03::__Cr___hash_const_efe50(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base_db03::__Cr___hash_const_efe50(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_db03::__Cr___hash_const_efe50(nd) == hash
                        && (*Self::key_eq_const(this)).__Cr_call_pair_const_string_string_ref_string_ref_const_efb36(
                            __hash_node_459f::__Cr___get_value_fb96a(__hash_node_base_db03::__Cr___upcast_0e025(nd)),
                            __k,
                        )
                    {
                        return __hash_const_iterator_5cea::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }
}

impl __hash_table_5868 {
    pub unsafe fn find_vector_const_Type_ptr(
        this: *const Self,
        __k: *const vector_const_Type_ptr,
    ) -> __hash_const_iterator_e0e9 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_2209::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_b6af::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_b6af::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_b6af::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(__hash_node_57fd::__get_value(__hash_node_base_b6af::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator_e0e9::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_251f {
    pub unsafe fn find_vector_const_Type_ptr(
        this: *const Self,
        __k: *const vector_const_Type_ptr,
    ) -> __hash_const_iterator_8e26 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_8d79::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_c57a::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_c57a::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_c57a::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(__hash_node_0906::__get_value(__hash_node_base_c57a::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator_8e26::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr_find_string_string_ref_const_1813_84a75(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        let bc = Self::__Cr_bucket_count_const_17068(this);
        if bc != 0 && Self::__Cr_size_const_af46b(this) != 0 {
            let hash: usize =
                (*(Self::__Cr_hash_function_const_d1435(this) as *const __string_hash_i8_allocator_i8)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_50bfb(hash, bc);
            let mut nd = *unique_ptr_f517::__Cr_op_index_usize_const_cb19d(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(nd)
                        || __Cr___constrain_hash_usize_usize_50bfb(
                            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_919ef(nd) == hash
                        && (*Self::__Cr_key_eq_const_5b2b8(this)).__Cr_call_string_ref_string_ref_const_42fcf(
                            __hash_node_string_void_ptr::__Cr___get_value_0152b(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_7abf0(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_e5fe7(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::__Cr_end_const_2012e(this)
    }
}

impl __hash_table_6a05 {
    pub unsafe fn __construct_node_hash_const_ClassType_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *mut *const ClassType,
    ) -> unique_ptr_6e55 {
        let na: *mut allocator_5322 = Self::__node_alloc(this);
        let mut h = unique_ptr_6e55::new_0e72(
            allocator_traits_46d2::allocate(na, 1),
            __hash_node_destructor_0eee::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_305c(unique_ptr_6e55::op_deref_f5db(&raw const h), __hash, *na, *__args);
        (*unique_ptr_6e55::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn __construct_node_hash_Macro_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const *const Macro,
    ) -> unique_ptr_fa59 {
        let na: *mut allocator_aeae = Self::__node_alloc(this);
        let mut h = unique_ptr_fa59::new_8c83(
            allocator_traits_e50a::allocate(na, 1),
            __hash_node_destructor_da7d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_99a8(unique_ptr_fa59::op_deref_0345(&raw const h), __hash, *na, *__args);
        (*unique_ptr_fa59::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_adc8 {
    pub unsafe fn __construct_node_hash_1723(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_ClassType_ptr_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_c752 {
        let na: *mut allocator_fa56 = Self::__node_alloc(this);
        let mut h = unique_ptr_c752::new_87f9(
            allocator_traits_fcf9::allocate(na, 1),
            __hash_node_destructor_f611::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a23b(unique_ptr_c752::op_deref_7ac8(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_c752::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_d359 {
    pub unsafe fn __construct_node_hash_pair_const_Declarable_ptr_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut __Cr_pair_const_Declarable_ptr_usize_df493,
    ) -> unique_ptr_0f00 {
        let na: *mut allocator_9ae8 = Self::__node_alloc(this);
        let mut h = unique_ptr_0f00::new_fb2b(
            allocator_traits_4491::allocate(na, 1),
            __hash_node_destructor_022c::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1e5e(unique_ptr_0f00::op_deref_2125(&raw const h), __hash, *na, *__args);
        (*unique_ptr_0f00::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_9e14 {
    pub unsafe fn __construct_node_hash_3a4f(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
        __args_4: *mut tuple,
    ) -> unique_ptr_a644 {
        let na: *mut allocator_5d46 = Self::__node_alloc(this);
        let mut h = unique_ptr_a644::new_ec1c(
            allocator_traits_73ed::allocate(na, 1),
            __hash_node_destructor_5f64::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_10e0(unique_ptr_a644::op_deref_8911(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_a644::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_hash_e329(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_Expression_ptr_ref_be346,
        __args_4: *mut tuple,
    ) -> unique_ptr_a644 {
        let na: *mut allocator_5d46 = Self::__node_alloc(this);
        let mut h = unique_ptr_a644::new_ec1c(
            allocator_traits_73ed::allocate(na, 1),
            __hash_node_destructor_5f64::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ed4a(unique_ptr_a644::op_deref_8911(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_a644::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_caa5 {
    pub unsafe fn __construct_node_hash_pair_const_Field_ptr_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut __Cr_pair_const_Field_ptr_usize_5a304,
    ) -> unique_ptr_ccda {
        let na: *mut allocator_4e65 = Self::__node_alloc(this);
        let mut h = unique_ptr_ccda::new_3631(
            allocator_traits_f8bd::allocate(na, 1),
            __hash_node_destructor_68c9::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_80b8(unique_ptr_ccda::op_deref_dccf(&raw const h), __hash, *na, *__args);
        (*unique_ptr_ccda::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_179b {
    pub unsafe fn __construct_node_hash_pair_const_Value_ptr_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut __Cr_pair_const_Value_ptr_usize_4884e,
    ) -> unique_ptr_91e8 {
        let na: *mut allocator_a5f0 = Self::__node_alloc(this);
        let mut h = unique_ptr_91e8::new_419a(
            allocator_traits_1cd9::allocate(na, 1),
            __hash_node_destructor_2a34::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b9cb(unique_ptr_91e8::op_deref_da64(&raw const h), __hash, *na, *__args);
        (*unique_ptr_91e8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_29a1 {
    pub unsafe fn __construct_node_hash_39ef(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args_4: *mut tuple,
    ) -> unique_ptr_1e5d {
        let na: *mut allocator_a10f = Self::__Cr___node_alloc_87a35(this);
        let mut h = unique_ptr_1e5d::new_6fae(
            allocator_traits_342b::__Cr_allocate_allocator_a10f_ref_usize_d6aee(na, 1),
            __hash_node_destructor_7f58::__Cr_new_allocator_a10f_ref_bool_1e5a4(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a2c0(unique_ptr_1e5d::op_deref_a99d(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_1e5d::__Cr_get_deleter_7f542(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_5d2b {
    pub unsafe fn __construct_node_hash_64ad(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> unique_ptr_dba7 {
        let na: *mut allocator_617b = Self::__node_alloc(this);
        let mut h = unique_ptr_dba7::new_4f90(
            allocator_traits_06d9::allocate(na, 1),
            __hash_node_destructor_fb22::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_3507(unique_ptr_dba7::op_deref_adfc(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_dba7::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_05a1 {
    pub unsafe fn __construct_node_hash_2b5b(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> unique_ptr_b2ad {
        let na: *mut allocator_e4eb = Self::__node_alloc(this);
        let mut h = unique_ptr_b2ad::new_db10(
            allocator_traits_3401::allocate(na, 1),
            __hash_node_destructor_56b4::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d757(unique_ptr_b2ad::op_deref_741e(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_b2ad::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_67aa {
    pub unsafe fn __construct_node_hash_pair_const_string_string_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const pair_const_string_string,
    ) -> unique_ptr_2c64 {
        let na: *mut allocator_0e5e = Self::__Cr___node_alloc_91f43(this);
        let mut h = unique_ptr_2c64::new_8c5b(
            allocator_traits_b7ad::__Cr_allocate_allocator_0e5e_ref_usize_5d3b9(na, 1),
            __hash_node_destructor_a84b::__Cr_new_allocator_0e5e_ref_bool_b1d05(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_72a6(unique_ptr_2c64::op_deref_fb5d(&raw const h), __hash, *na, __args);
        (*unique_ptr_2c64::__Cr_get_deleter_e36f8(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_46de {
    pub unsafe fn __construct_node_hash_b3b4(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> unique_ptr_2438 {
        let na: *mut allocator_d05e = Self::__node_alloc(this);
        let mut h = unique_ptr_2438::new_304d(
            allocator_traits_cdeb::allocate(na, 1),
            __hash_node_destructor_c28e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e317(unique_ptr_2438::op_deref_d2b3(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_2438::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_9907 {
    pub unsafe fn __construct_node_hash_ab28(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> unique_ptr_297a {
        let na: *mut allocator_9476 = Self::__Cr___node_alloc_9a58b(this);
        let mut h = unique_ptr_297a::new_c3f0(
            allocator_traits_77e5::__Cr_allocate_allocator_9476_ref_usize_2f389(na, 1),
            __hash_node_destructor_2beb::__Cr_new_allocator_9476_ref_bool_6e798(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8e43(unique_ptr_297a::op_deref_cff8(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_297a::__Cr_get_deleter_cec13(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_5868 {
    pub unsafe fn __construct_node_hash_ce2a(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_vector_const_Type_ptr_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_5458 {
        let na: *mut allocator_cab2 = Self::__node_alloc(this);
        let mut h = unique_ptr_5458::new_573b(
            allocator_traits_c460::allocate(na, 1),
            __hash_node_destructor_4a5c::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1754(unique_ptr_5458::op_deref_9dad(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_5458::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_251f {
    pub unsafe fn __construct_node_hash_2d50(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_vector_const_Type_ptr_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_48ba {
        let na: *mut allocator_4602 = Self::__node_alloc(this);
        let mut h = unique_ptr_48ba::new_e66d(
            allocator_traits_941a::allocate(na, 1),
            __hash_node_destructor_ae10::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d9c1(unique_ptr_48ba::op_deref_81c7(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_48ba::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __construct_node_hash_pair_usize_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_usize_usize,
    ) -> unique_ptr_ab0b {
        let na: *mut allocator_13de = Self::__Cr___node_alloc_73e52(this);
        let mut h = unique_ptr_ab0b::new_fae9(
            allocator_traits_70da::__Cr_allocate_allocator_13de_ref_usize_7a506(na, 1),
            __hash_node_destructor_73da::__Cr_new_allocator_13de_ref_bool_21c49(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ae3b(unique_ptr_ab0b::op_deref_47f0(&raw const h), __hash, *na, *__args);
        (*unique_ptr_ab0b::__Cr_get_deleter_7f7b0(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_4eec {
    pub unsafe fn __construct_node_hash_pair_Callable_ptr_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_Callable_ptr_usize,
    ) -> unique_ptr_479e {
        let na: *mut allocator_9344 = Self::__node_alloc(this);
        let mut h = unique_ptr_479e::new_ae90(
            allocator_traits_ceed::allocate(na, 1),
            __hash_node_destructor_eb78::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_58c0(unique_ptr_479e::op_deref_9da6(&raw const h), __hash, *na, *__args);
        (*unique_ptr_479e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr___construct_node_hash_string_ref_usize_string_ref_1855_b6c98(
        this: *mut Self,
        __hash: usize,
        __args: *const string,
    ) -> unique_ptr_3daf {
        let na: *mut allocator___hash_node_string_void_ptr = Self::__Cr___node_alloc_7b9e8(this);
        let mut h = unique_ptr_3daf::new_b2e9(
            allocator_traits_5957::__Cr_allocate_allocator___hash_node_string_void_ptr_ref_usize_5e0a8(na, 1),
            __hash_node_destructor_3557::__Cr_new_allocator___hash_node_string_void_ptr_ref_bool_6e220(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_096d(unique_ptr_3daf::op_deref_db25(&raw const h), __hash, *na, __args);
        (*unique_ptr_3daf::__Cr_get_deleter_9636e(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn __construct_node_hash_Block_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const *mut Block,
    ) -> unique_ptr_e2be {
        let na: *mut allocator___hash_node_Block_ptr_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_e2be::new_e5c8(
            allocator_traits_8ed2::allocate(na, 1),
            __hash_node_destructor_6199::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_fe62(unique_ptr_e2be::op_deref_6ba1(&raw const h), __hash, *na, *__args);
        (*unique_ptr_e2be::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_d3ae {
    pub unsafe fn __construct_node_hash_BuiltinPointerType(
        this: *mut Self,
        __hash: usize,
        __args: *mut BuiltinPointerType,
    ) -> unique_ptr_c8ee {
        let na: *mut allocator_9202 = Self::__node_alloc(this);
        let mut h = unique_ptr_c8ee::new_9e56(
            allocator_traits_cd13::allocate(na, 1),
            __hash_node_destructor_a145::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b1c7(unique_ptr_c8ee::op_deref_c3c6(&raw const h), __hash, *na, __args);
        (*unique_ptr_c8ee::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_UnionType_132e {
    pub unsafe fn __construct_node_hash_UnionType(
        this: *mut Self,
        __hash: usize,
        __args: *mut UnionType,
    ) -> unique_ptr_8f75 {
        let na: *mut allocator___hash_node_UnionType_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_8f75::new_d49c(
            allocator_traits_3276::allocate(na, 1),
            __hash_node_destructor_daab::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_f0d1(unique_ptr_8f75::op_deref_05f0(&raw const h), __hash, *na, __args);
        (*unique_ptr_8f75::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_b533) -> __hash_iterator_ee00 {
        let np = __p.__node_;
        rt::check!(op_ne(__p, __hash_const_iterator_b533::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_ee00::new(np);
        __hash_iterator_ee00::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_fa59;
        r
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_ed97) -> __hash_iterator_c822 {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_ed97_ref(__p, __hash_const_iterator_ed97::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_c822::new(np);
        __hash_iterator_c822::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_e2be;
        r
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn __erase_unique_const_Macro_ptr(this: *mut Self, __k: *const *const Macro) -> usize {
        let i = Self::find_const_Macro_ptr(this, __k);
        if op_eq___hash_iterator_ee00_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_b533::new(i));
        1
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn __erase_unique_Block_ptr(this: *mut Self, __k: *const *mut Block) -> usize {
        let i = Self::find_Block_ptr(this, __k);
        if op_eq___hash_iterator_c822_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_ed97::new(i));
        1
    }
}

impl __hash_table_const_Macro_ptr_58cf {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_b533) -> unique_ptr_fa59 {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_6e6e::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_6e6e>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_6e6e::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_a39c::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_6e6e>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_fa59::new_8c83(
            __hash_node_base_6e6e::__upcast(cn),
            __hash_node_destructor_da7d::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_Block_ptr_6073 {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_ed97) -> unique_ptr_e2be {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_9947::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_9947>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_50bfb(__hash_node_base_9947::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_a298::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_9947>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_e2be::new_e5c8(
            __hash_node_base_9947::__upcast(cn),
            __hash_node_destructor_6199::new(Self::__node_alloc(this), true),
        )
    }
}
