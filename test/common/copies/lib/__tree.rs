// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::__functional::operations::__Cr_less_8c751;
use crate::lib::__memory::allocator::{
    allocator, allocator_6714, allocator___tree_node_Expectation_void_ptr, allocator_a564, allocator_ce09,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_141e_5141e, unique_ptr_0368, unique_ptr_1b56, unique_ptr_2de0, unique_ptr_32a6, unique_ptr_53e9,
    unique_ptr_abc7, unique_ptr_c0bd,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_e4bd9, __tree_0d79, __tree_0d79___emplace_unique_d44a_Lambda_1078,
    __tree_0d79___emplace_unique_d44a_Lambda_1090, __tree_0d79___tree_deleter, __tree_3565,
    __tree_3565___emplace_unique_1513_Lambda_1078, __tree_3565___emplace_unique_1513_Lambda_1090,
    __tree_3565___emplace_unique_5f6a_Lambda_1078, __tree_3565___emplace_unique_5f6a_Lambda_1090,
    __tree_3565___tree_deleter, __tree_7745, __tree_7745___emplace_unique_b071_Lambda_1078,
    __tree_7745___emplace_unique_b071_Lambda_1090, __tree_7fba, __tree_7fba___emplace_unique_eb7f_Lambda_1078,
    __tree_7fba___emplace_unique_eb7f_Lambda_1090, __tree_7fba___tree_deleter, __tree_8493,
    __tree_8493___emplace_unique_8bc3_Lambda_1078, __tree_8493___emplace_unique_8bc3_Lambda_1090,
    __tree_8493___tree_deleter, __tree_9d5c, __tree_9d5c___emplace_unique_24f8_Lambda_1078,
    __tree_9d5c___emplace_unique_24f8_Lambda_1090, __tree_9d5c___tree_deleter, __tree_9e4a,
    __tree_9e4a___emplace_unique_string_1af0_Lambda_1078, __tree_9e4a___emplace_unique_string_1af0_Lambda_1090,
    __tree_9e4a___tree_deleter, __tree_Expectation_Less_709c,
    __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078,
    __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090,
    __tree_Expectation_Less_709c___tree_deleter, __tree_const_iterator_1207, __tree_const_iterator_15a6,
    __tree_const_iterator_6257, __tree_const_iterator_adaf, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_iterator_1379, __tree_iterator_3d2c, __tree_iterator_70c9, __tree_iterator_8063,
    __tree_iterator_Expectation_3c19, __tree_iterator_b0dc, __tree_iterator_c4b4, __tree_iterator_eaa4,
    __tree_node_4bde, __tree_node_505a, __tree_node___value_type_i32_u32_void_ptr, __tree_node_ae30,
    __tree_node_base_void_ptr, __tree_node_destructor,
};
use crate::lib::__type_traits::make_transparent::__Cr___as_transparent_T_47_711c7;
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_e8545, __lazy_compare_result, __lazy_compare_result_9e62,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_i32_deb7, pair_const_string_fc4f,
    pair_const_vector_u16_Global_Module,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Global_Context, vector_u16};
use crate::lib::map::{
    __lazy_synth_three_way_comparator_6226, __lazy_synth_three_way_comparator_6e73,
    __lazy_synth_three_way_comparator_b287, map_i32_u32,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{__value_type_i32_fd3b, __value_type_string_2407, __value_type_vector_u16_Global_Module};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_0f9b, __construct_at_4f2b, __construct_at_5235, __construct_at_7ef4, __construct_at_bdf2,
    __construct_at_c1a2, __construct_at_f9f1,
};
use crate::test_::common::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_Expectation_f834, __try_key_extraction_WasmOpcode_089f,
    __try_key_extraction_const_void_ptr_3d06, __try_key_extraction_i32_Lambda_3683,
    __try_key_extraction_i32_Lambda_71fa, __try_key_extraction_i32_Lambda_a73c,
    __try_key_extraction_string_Lambda_1f4e, __try_key_extraction_vector_u16_2fe4,
    __try_key_extraction_vector_u16_f2c8,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{Expectation, Expectation_Less};
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;

impl __tree_node_ae30 {
    #[inline]
    pub unsafe fn ctor_d3ce(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const *const rt::c_void>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_e6d1(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7> {
    #[inline]
    pub unsafe fn ctor_5112(
        this: *mut Self,
        __na: allocator_a564,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_a564>::construct_4cb6(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f> {
    #[inline]
    pub unsafe fn ctor_7ab5(
        this: *mut Self,
        __na: allocator_6714,
        __args: *mut basic_string<i8>,
        __args_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_6714>::construct_1b89(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module> {
    #[inline]
    pub unsafe fn ctor_e687(
        this: *mut Self,
        __na: allocator_ce09,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const vector_u16>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ce09>::construct_1ca1(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_305e(
        this: *mut Self,
        __na: allocator_ce09,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut vector_u16>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ce09>::construct_c332(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_4bde {
    #[inline]
    pub unsafe fn ctor_748f(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const u32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_bf8f5::<
            WasmOpcode,
            u32,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<Expectation, Expectation> {
    #[inline]
    pub unsafe fn ctor_de5a(
        this: *mut Self,
        __na: allocator___tree_node_Expectation_void_ptr,
        __args: *const Expectation,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator___tree_node_Expectation_void_ptr>::construct_Expectation_Expectation_ref_0(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<allocator<__tree_node_ae30>> {
    #[inline]
    pub unsafe fn call___tree_node_ae30_ptr(this: *mut Self, __p: *mut __tree_node_ae30) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_ae30>>::destroy_58ea(
                *(*this).__na_,
                __tree_node_ae30::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_ae30>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_a564> {
    #[inline]
    pub unsafe fn call___tree_node_1b90_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_a564>::destroy_ae03(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_i32_fd3b, pair_const_i32_deb7>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_a564>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_505a>> {
    #[inline]
    pub unsafe fn call___tree_node_505a_ptr(this: *mut Self, __p: *mut __tree_node_505a) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_505a>>::destroy_e4e8(
                *(*this).__na_,
                __tree_node_505a::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_505a>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_6714> {
    #[inline]
    pub unsafe fn call___tree_node_050a_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_6714>::destroy_3169(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_2407, pair_const_string_fc4f>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_6714>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_ce09> {
    #[inline]
    pub unsafe fn call___tree_node_6795_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_ce09>::destroy_1c1c(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_ce09>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_4bde>> {
    #[inline]
    pub unsafe fn call___tree_node_4bde_ptr(this: *mut Self, __p: *mut __tree_node_4bde) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_4bde>>::destroy_9af5(
                *(*this).__na_,
                __tree_node_4bde::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_4bde>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator___tree_node_Expectation_void_ptr> {
    #[inline]
    pub unsafe fn call___tree_node_Expectation_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<Expectation, Expectation>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator___tree_node_Expectation_void_ptr>::destroy_Expectation_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<Expectation, Expectation>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator___tree_node_Expectation_void_ptr>::__Cr_deallocate_T_T_usize_3a201(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn __Cr_dtor_0187f(this: *mut Self) {
        Self::destroy___tree_node_ae30_ptr(this, Self::__root::<__tree_node_ae30>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_d44a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *const rt::c_void>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1379, bool> {
        __try_key_extraction_const_void_ptr_3d06(
            __tree_0d79___emplace_unique_d44a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_0d79___emplace_unique_d44a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_ae30_ptr(this: *mut Self, __nd: *mut __tree_node_ae30) {
        __tree_0d79___tree_deleter::call___tree_node_ae30_ptr(
            &mut __tree_0d79___tree_deleter::new(this as *mut allocator<__tree_node_ae30>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_35fa(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const *const rt::c_void>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_141e_5141e {
        let na = Self::__node_alloc::<allocator<__tree_node_ae30>>(this);
        let mut h = __Cr_unique_ptr_141e_5141e::new_T_T_176(
            allocator_traits::<allocator<__tree_node_ae30>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_ae30>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_4f2b(__Cr_unique_ptr_141e_5141e::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_141e_5141e::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_1207(
        this: *mut Self,
        __p: __tree_const_iterator_1207,
    ) -> __tree_iterator_1379 {
        let np = __tree_const_iterator_1207::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_ae30>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_ae30>>(this);
        allocator_traits::<allocator<__tree_node_ae30>>::destroy_58ea(
            *na,
            __tree_const_iterator_1207::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<*const rt::c_void, MockObjectState>,
        );
        allocator_traits::<allocator<__tree_node_ae30>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __count_unique_const_void_ptr(this: *const Self, __k: *const *const rt::c_void) -> usize {
        let mut rt_ = Self::__root::<__tree_node_ae30>(this);
        let comp = __lazy_synth_three_way_comparator_6226::__Cr_new_T_c446b(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_6226::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __k,
                __tree_node_ae30::__get_value(rt_),
            );
            if __lazy_compare_result_9e62::__Cr___less_const_d9773(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ae30>(
                    (*rt_).base.base.__left_,
                );
            } else if __lazy_compare_result_9e62::__Cr___greater_const_b700b(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ae30>(
                    (*rt_).base.__right_,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __Cr_dtor_b160a(this: *mut Self) {
        Self::destroy___tree_node_1b90_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_8bc3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_70c9, bool> {
        __try_key_extraction_i32_Lambda_a73c(
            __tree_8493___emplace_unique_8bc3_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_8493___emplace_unique_8bc3_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_1b90_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
    ) {
        __tree_8493___tree_deleter::call___tree_node_1b90_ptr(
            &mut __tree_8493___tree_deleter::new(this as *mut allocator_a564),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_ac409(this: *mut Self) {
        Self::destroy___tree_node_1b90_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>>(this),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __construct_node_cee4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_c0bd {
        let na = Self::__node_alloc::<allocator_a564>(this);
        let mut h = unique_ptr_c0bd::new_T_T_176(
            allocator_traits::<allocator_a564>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_a564>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_bdf2(unique_ptr_c0bd::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_c0bd::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_15a6(
        this: *mut Self,
        __p: __tree_const_iterator_15a6,
    ) -> __tree_iterator_70c9 {
        let np = __tree_const_iterator_15a6::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<
            __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
        >(this, np);
        let na = Self::__node_alloc::<allocator_a564>(this);
        allocator_traits::<allocator_a564>::destroy_ae03(
            *na,
            __tree_const_iterator_15a6::__Cr_op_deref_const_5e1ef(&raw const __p) as *mut pair_const_i32_deb7,
        );
        allocator_traits::<allocator_a564>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __Cr_dtor_668e3(this: *mut Self) {
        Self::destroy___tree_node_505a_ptr(this, Self::__root::<__tree_node_505a>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_eb7f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_b0dc, bool> {
        __try_key_extraction_i32_Lambda_3683(
            __tree_7fba___emplace_unique_eb7f_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_7fba___emplace_unique_eb7f_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_505a_ptr(this: *mut Self, __nd: *mut __tree_node_505a) {
        __tree_7fba___tree_deleter::call___tree_node_505a_ptr(
            &mut __tree_7fba___tree_deleter::new(this as *mut allocator<__tree_node_505a>),
            __nd,
        );
    }

    pub unsafe fn erase___tree_const_iterator_adaf(
        this: *mut Self,
        __p: __tree_const_iterator_adaf,
    ) -> __tree_iterator_b0dc {
        let np = __tree_const_iterator_adaf::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_505a>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_505a>>(this);
        allocator_traits::<allocator<__tree_node_505a>>::destroy_e4e8(
            *na,
            __tree_const_iterator_adaf::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<i32, vector_Global_Context>,
        );
        allocator_traits::<allocator<__tree_node_505a>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __Cr_dtor_b1153(this: *mut Self) {
        Self::destroy___tree_node_050a_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_1af0(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> pair<__tree_iterator_eaa4, bool> {
        __try_key_extraction_string_Lambda_1f4e(
            __tree_9e4a___emplace_unique_string_1af0_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_9e4a___emplace_unique_string_1af0_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_050a_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
    ) {
        __tree_9e4a___tree_deleter::call___tree_node_050a_ptr(
            &mut __tree_9e4a___tree_deleter::new(this as *mut allocator_6714),
            __nd,
        );
    }

    pub unsafe fn __construct_node_string_4fa8(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> unique_ptr_1b56 {
        let na = Self::__node_alloc::<allocator_6714>(this);
        let mut h = unique_ptr_1b56::new_T_T_176(
            allocator_traits::<allocator_6714>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_6714>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7ef4(unique_ptr_1b56::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_1b56::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __Cr_dtor_fc3ae(this: *mut Self) {
        Self::destroy___tree_node_6795_ptr(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_1513(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const vector_u16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3d2c, bool> {
        __try_key_extraction_vector_u16_2fe4(
            __tree_3565___emplace_unique_1513_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3565___emplace_unique_1513_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_5f6a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut vector_u16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3d2c, bool> {
        __try_key_extraction_vector_u16_f2c8(
            __tree_3565___emplace_unique_5f6a_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_3565___emplace_unique_5f6a_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn find_vector_u16(this: *mut Self, __key: *const vector_u16) -> __tree_iterator_3d2c {
        let mut parts = Self::__find_equal_vector_u16(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
            >(this);
        }
        __tree_iterator_3d2c::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn destroy___tree_node_6795_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    ) {
        __tree_3565___tree_deleter::call___tree_node_6795_ptr(
            &mut __tree_3565___tree_deleter::new(this as *mut allocator_ce09),
            __nd,
        );
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_vector_u16(
        this: *mut Self,
        __v: *const vector_u16,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<vector_u16, Global<Module>>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_b287::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_b287::call_vector_u16_ref(&raw const comp, __v, __Cr___tree_node_c55ed::<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_vector_u16_Global_Module,
                                pair_const_vector_u16_Global_Module,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<
                                __value_type_vector_u16_Global_Module,
                                pair_const_vector_u16_Global_Module,
                            >,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_bb10(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const vector_u16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_abc7 {
        let na = Self::__node_alloc::<allocator_ce09>(this);
        let mut h = unique_ptr_abc7::new_T_T_176(
            allocator_traits::<allocator_ce09>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ce09>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0f9b(unique_ptr_abc7::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_abc7::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_ffa4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut vector_u16>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_abc7 {
        let na = Self::__node_alloc::<allocator_ce09>(this);
        let mut h = unique_ptr_abc7::new_T_T_176(
            allocator_traits::<allocator_ce09>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ce09>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_c1a2(unique_ptr_abc7::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_abc7::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_6257(
        this: *mut Self,
        __p: __tree_const_iterator_6257,
    ) -> __tree_iterator_3d2c {
        let np = __tree_const_iterator_6257::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<
            __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
        >(this, np);
        let na = Self::__node_alloc::<allocator_ce09>(this);
        allocator_traits::<allocator_ce09>::destroy_1c1c(
            *na,
            __tree_const_iterator_6257::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair_const_vector_u16_Global_Module,
        );
        allocator_traits::<allocator_ce09>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_vector_u16(this: *mut Self, __k: *const vector_u16) -> usize {
        let i = Self::find_vector_u16(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type_vector_u16_Global_Module,
            __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
        >(
            i,
            Self::end::<
                __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
            >(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_6257(this, __tree_const_iterator_6257::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __Cr_dtor_e4162(this: *mut Self) {
        Self::destroy___tree_node_4bde_ptr(this, Self::__root::<__tree_node_4bde>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_24f8(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_c4b4, bool> {
        __try_key_extraction_WasmOpcode_089f(
            __tree_9d5c___emplace_unique_24f8_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_9d5c___emplace_unique_24f8_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_4bde_ptr(this: *mut Self, __nd: *mut __tree_node_4bde) {
        __tree_9d5c___tree_deleter::call___tree_node_4bde_ptr(
            &mut __tree_9d5c___tree_deleter::new(this as *mut allocator<__tree_node_4bde>),
            __nd,
        );
    }

    pub unsafe fn __find_equal_WasmOpcode(
        this: *mut Self,
        __v: *const WasmOpcode,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_4bde>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<WasmOpcode, map_i32_u32>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_6e73::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_6e73::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_4bde::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, u32>::__Cr___less_const_d157f(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_4bde,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4bde>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, u32>::__Cr___greater_const_0d593(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_4bde,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4bde>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4bde, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_ab2e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_2de0 {
        let na = Self::__node_alloc::<allocator<__tree_node_4bde>>(this);
        let mut h = unique_ptr_2de0::new_T_T_176(
            allocator_traits::<allocator<__tree_node_4bde>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_4bde>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5235(unique_ptr_2de0::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2de0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __Cr_dtor_2d064(this: *mut Self) {
        Self::destroy___tree_node_Expectation_void_ptr_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<Expectation, Expectation>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_Expectation_ref(
        this: *mut Self,
        __args: *const Expectation,
    ) -> pair<__tree_iterator_Expectation_3c19, bool> {
        __try_key_extraction_Expectation_f834(
            __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_Expectation_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<Expectation, Expectation>,
    ) {
        __tree_Expectation_Less_709c___tree_deleter::call___tree_node_Expectation_void_ptr_ptr(
            &mut __tree_Expectation_Less_709c___tree_deleter::new(
                this as *mut allocator___tree_node_Expectation_void_ptr,
            ),
            __nd,
        );
    }

    pub unsafe fn __find_equal_Expectation(
        this: *mut Self,
        __v: *const Expectation,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<Expectation, Expectation>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<Expectation_Less, Expectation>::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<Expectation_Less, Expectation>::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<Expectation, Expectation>::__get_value(nd),
            );
            if __lazy_compare_result::<Expectation_Less, Expectation>::__Cr___less_const_5d680(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<Expectation, Expectation>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<Expectation, Expectation>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<Expectation_Less, Expectation>::__Cr___greater_const_4af5d(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<Expectation, Expectation>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<Expectation, Expectation>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<Expectation, Expectation>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_Expectation_ref(this: *mut Self, __args: *const Expectation) -> unique_ptr_53e9 {
        let na = Self::__node_alloc::<allocator___tree_node_Expectation_void_ptr>(this);
        let mut h = unique_ptr_53e9::new_T_T_176(
            allocator_traits::<allocator___tree_node_Expectation_void_ptr>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator___tree_node_Expectation_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_f9f1(unique_ptr_53e9::op_deref(&raw const h), *na, __args);
        (*unique_ptr_53e9::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __emplace_unique_b071(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_8063, bool> {
        __try_key_extraction_i32_Lambda_71fa(
            __tree_7745___emplace_unique_b071_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_7745___emplace_unique_b071_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_0d79___emplace_unique_d44a_Lambda_1078 {
    #[inline]
    pub unsafe fn call_void_ptr_ref(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const *const rt::c_void>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1379, bool> {
        let mut parts = __tree_0d79::__Cr___find_equal_T_1944_46ebf((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ae30>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0d79::__construct_node_35fa((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_0d79::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_ae30, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_141e_5141e::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_141e_5141e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1379, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1379::new_T(r), inserted)
    }
}

impl __tree_8493___emplace_unique_8bc3_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_a458e(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_70c9, bool> {
        let mut parts = __tree_8493::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_8493::__construct_node_cee4((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_8493::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_c0bd::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_c0bd::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_70c9, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_70c9::new_T(r), inserted)
    }
}

impl __tree_7fba___emplace_unique_eb7f_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_e7bcf(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_b0dc, bool> {
        let mut parts = __tree_7fba::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_505a>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7fba::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_b7263(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_7fba::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_505a, __tree_node_base_void_ptr>(
                    unique_ptr_0368::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0368::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_b0dc, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_b0dc::new_T(r), inserted)
    }
}

impl __tree_7745___emplace_unique_b071_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_6cd19(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_8063, bool> {
        let mut parts = __tree_7745::__Cr___find_equal_i32_ref_1944_6bd21((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_u32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_7745::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_13193(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_7745::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_u32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_32a6::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_32a6::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_8063, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_8063::new_T(r), inserted)
    }
}

impl __tree_9e4a___emplace_unique_string_1af0_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_TypeParameterizedTestSuit(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
        __args2_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> pair<__tree_iterator_eaa4, bool> {
        let mut parts = __tree_9e4a::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_9e4a::__construct_node_string_4fa8((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_9e4a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_1b56::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_1b56::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_eaa4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_eaa4::new_T(r), inserted)
    }
}

impl __tree_3565___emplace_unique_1513_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_vector_u16_ref_piecewise_construct_t_ref_tuple__3e4a4(
        this: *const Self,
        __key: *const vector_u16,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const vector_u16>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3d2c, bool> {
        let mut parts = __tree_3565::__find_equal_vector_u16((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3565::__construct_node_bb10((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_3565::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_abc7::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_abc7::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3d2c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3d2c::new_T(r), inserted)
    }
}

impl __tree_3565___emplace_unique_5f6a_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_vector_u16_ref_piecewise_construct_t_ref_tuple__551f3(
        this: *const Self,
        __key: *const vector_u16,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut vector_u16>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_3d2c, bool> {
        let mut parts = __tree_3565::__find_equal_vector_u16((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_3565::__construct_node_ffa4((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_3565::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_abc7::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_abc7::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_3d2c, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_3d2c::new_T(r), inserted)
    }
}

impl __tree_9d5c___emplace_unique_24f8_Lambda_1078 {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref(
        this: *const Self,
        __key: *const WasmOpcode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_c4b4, bool> {
        let mut parts = __tree_9d5c::__find_equal_WasmOpcode((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4bde>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_9d5c::__construct_node_ab2e((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_9d5c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4bde, __tree_node_base_void_ptr>(
                    unique_ptr_2de0::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_2de0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_c4b4, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_c4b4::new_T(r), inserted)
    }
}

impl __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Expectation_ref(
        this: *const Self,
        __key: *const Expectation,
        __args2: *const Expectation,
    ) -> pair<__tree_iterator_Expectation_3c19, bool> {
        let mut parts = __tree_Expectation_Less_709c::__find_equal_Expectation((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<Expectation, Expectation>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_Expectation_Less_709c::__construct_node_Expectation_ref((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_Expectation_Less_709c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<Expectation, Expectation>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_53e9::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_53e9::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_Expectation_3c19, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_Expectation_3c19::new_T(r),
            inserted,
        )
    }
}

impl __tree_0d79___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_ae30_ptr(this: *mut Self, __ptr: *mut __tree_node_ae30) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_ae30_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ae30>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_ae30>>::destroy_58ea(
            *(*this).__alloc_,
            __tree_node_ae30::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_ae30>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_ae30_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_ae30>(right),
        );
    }
}

impl __tree_8493___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_1b90_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_1b90_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_a564>::destroy_ae03(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_i32_fd3b, pair_const_i32_deb7>::__get_value(__ptr),
        );
        allocator_traits::<allocator_a564>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_1b90_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
            >(right),
        );
    }
}

impl __tree_7fba___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_505a_ptr(this: *mut Self, __ptr: *mut __tree_node_505a) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_505a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_505a>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_505a>>::destroy_e4e8(
            *(*this).__alloc_,
            __tree_node_505a::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_505a>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_505a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_505a>(right),
        );
    }
}

impl __tree_9e4a___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_050a_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_050a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_6714>::destroy_3169(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_2407, pair_const_string_fc4f>::__get_value(__ptr),
        );
        allocator_traits::<allocator_6714>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_050a_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
            >(right),
        );
    }
}

impl __tree_3565___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_6795_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_6795_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_ce09>::destroy_1c1c(*(*this).__alloc_, __Cr___tree_node_c55ed::<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>::__get_value(__ptr));
        allocator_traits::<allocator_ce09>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_6795_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
            >(right),
        );
    }
}

impl __tree_9d5c___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_4bde_ptr(this: *mut Self, __ptr: *mut __tree_node_4bde) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_4bde_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4bde>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_4bde>>::destroy_9af5(
            *(*this).__alloc_,
            __tree_node_4bde::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_4bde>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_4bde_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4bde>(right),
        );
    }
}

impl __tree_Expectation_Less_709c___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_Expectation_void_ptr_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<Expectation, Expectation>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_Expectation_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<Expectation, Expectation>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator___tree_node_Expectation_void_ptr>::destroy_Expectation_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<Expectation, Expectation>::__get_value(__ptr),
        );
        allocator_traits::<allocator___tree_node_Expectation_void_ptr>::__Cr_deallocate_T_T_usize_3a201(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call___tree_node_Expectation_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<Expectation, Expectation>,
            >(right),
        );
    }
}
