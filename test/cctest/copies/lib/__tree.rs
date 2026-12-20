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

use crate::lib::__memory::allocator::{allocator, allocator_0ea3, allocator_ba38};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::{unique_ptr_204b, unique_ptr_9bdb, unique_ptr_9ce7, unique_ptr_aa5e};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_e4bd9, __tree_0e0f,
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078,
    __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090, __tree_4bb4,
    __tree_4bb4___emplace_unique_b9af_Lambda_1078, __tree_4bb4___emplace_unique_b9af_Lambda_1090,
    __tree_4bb4___tree_deleter, __tree_5b03, __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078,
    __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090, __tree_70e7,
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078,
    __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090, __tree_70e7___tree_deleter,
    __tree_const_iterator_4338, __tree_const_iterator_b927, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_iterator_5673, __tree_iterator_72c6, __tree_iterator_7aa8, __tree_iterator_a890, __tree_node_5fd7,
    __tree_node___value_type_i32_usize_void_ptr, __tree_node_base_void_ptr, __tree_node_destructor,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo,
};
use crate::lib::string::basic_string;
use crate::opaque::{__value_type, __value_type_string_CcTest_ptr, __value_type_string_SymbolInfo};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::copies::lib::__memory::construct_at::{
    __construct_at_1eba, __construct_at_e47e, __construct_at_ea07,
};
use crate::test_::cctest::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_const_void_ptr_a3ec, __try_key_extraction_i32_Lambda_Lambda_pair_i32_usize,
    __try_key_extraction_string_Lambda_43ef, __try_key_extraction_string_Lambda_6719,
};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;

impl __tree_node_5fd7 {
    #[inline]
    pub unsafe fn ctor_4989(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_f5f9(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr> {
    #[inline]
    pub unsafe fn ctor_e768(
        this: *mut Self,
        __na: allocator_0ea3,
        __args: *mut basic_string<i8>,
        __args_3: *mut *mut CcTest,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_0ea3>::__Cr_construct_T_T_string_ref_T_361_59c63::<*mut CcTest>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo> {
    #[inline]
    pub unsafe fn ctor_80d3(
        this: *mut Self,
        __na: allocator_ba38,
        __args: *const basic_string<i8>,
        __args_3: *mut RegexParser_SymbolInfo,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ba38>::construct_09ad(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_destructor<allocator<__tree_node_5fd7>> {
    #[inline]
    pub unsafe fn call___tree_node_5fd7_ptr(this: *mut Self, __p: *mut __tree_node_5fd7) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_5fd7>>::destroy_3b33(
                *(*this).__na_,
                __tree_node_5fd7::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_5fd7>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_ba38> {
    #[inline]
    pub unsafe fn call___tree_node_98ed_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_ba38>::destroy_pair_const_string_SymbolInfo_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_ba38>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __Cr_dtor_22b0f(this: *mut Self) {
        Self::destroy___tree_node_5fd7_ptr(this, Self::__root::<__tree_node_5fd7>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_b9af(
        this: *mut Self,
        __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) -> pair<__tree_iterator_72c6, bool> {
        __try_key_extraction_const_void_ptr_a3ec(
            __tree_4bb4___emplace_unique_b9af_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4bb4___emplace_unique_b9af_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_const_void_ptr(
        this: *mut Self,
        __v: *const *const rt::c_void,
    ) -> __tree_iterator_72c6 {
        __tree_iterator_72c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl(this, __v),
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_5fd7_ptr(this: *mut Self, __nd: *mut __tree_node_5fd7) {
        __tree_4bb4___tree_deleter::call___tree_node_5fd7_ptr(
            &mut __tree_4bb4___tree_deleter::new(this as *mut allocator<__tree_node_5fd7>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_4944(
        this: *mut Self,
        __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) -> unique_ptr_aa5e {
        let na = Self::__node_alloc::<allocator<__tree_node_5fd7>>(this);
        let mut h = unique_ptr_aa5e::new_T_T_176(
            allocator_traits::<allocator<__tree_node_5fd7>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_5fd7>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ea07(unique_ptr_aa5e::op_deref(&raw const h), *na, __args);
        (*unique_ptr_aa5e::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_b927(
        this: *mut Self,
        __p: __tree_const_iterator_b927,
    ) -> __tree_iterator_72c6 {
        let np = __tree_const_iterator_b927::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_5fd7>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_5fd7>>(this);
        allocator_traits::<allocator<__tree_node_5fd7>>::destroy_3b33(
            *na,
            __tree_const_iterator_b927::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
        );
        allocator_traits::<allocator<__tree_node_5fd7>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_const_void_ptr(this: *mut Self, __k: *const *const rt::c_void) -> usize {
        let i = Self::__Cr_find_T_1259_24ba7(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<*const rt::c_void, SamplingTestHelper_CodeEventEntry>, __tree_node_5fd7>(
            i,
            Self::end::<__tree_node_5fd7>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_b927(this, __tree_const_iterator_b927::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __Cr_dtor_42540(this: *mut Self) {
        Self::destroy___tree_node_98ed_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_ref_SymbolInfo(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut RegexParser_SymbolInfo,
    ) -> pair<__tree_iterator_5673, bool> {
        __try_key_extraction_string_Lambda_6719(
            __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_98ed_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    ) {
        __tree_70e7___tree_deleter::call___tree_node_98ed_ptr(
            &mut __tree_70e7___tree_deleter::new(this as *mut allocator_ba38),
            __nd,
        );
    }

    pub unsafe fn __construct_node_string_ref_SymbolInfo(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut RegexParser_SymbolInfo,
    ) -> unique_ptr_9ce7 {
        let na = Self::__node_alloc::<allocator_ba38>(this);
        let mut h = unique_ptr_9ce7::new_T_T_176(
            allocator_traits::<allocator_ba38>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ba38>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e47e(unique_ptr_9ce7::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_9ce7::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_usize(
        this: *mut Self,
        __args: *mut pair<i32, usize>,
    ) -> pair<__tree_iterator_a890, bool> {
        __try_key_extraction_i32_Lambda_Lambda_pair_i32_usize(
            __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __emplace_unique_string_CcTest_ptr(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut *mut CcTest,
    ) -> pair<__tree_iterator_7aa8, bool> {
        __try_key_extraction_string_Lambda_43ef(
            __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_const_i8_ptr_i8_ptr_ref_const_1267_7a9dd(
        this: *const Self,
        __key: *const *const i8,
    ) -> __tree_const_iterator_4338 {
        let mut parts = Self::__Cr___find_equal_const_i8_ptr_i8_ptr_ref_const_1437_80139(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<
                __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>,
            >(this);
        }
        __tree_const_iterator_4338::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_const_i8_ptr_i8_ptr_ref_const_1437_80139(
        this: *const Self,
        __v: *const *const i8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__find_equal_i8_ptr_ref(this as *mut Self, __v)
    }

    pub unsafe fn __construct_node_string_CcTest_ptr(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut *mut CcTest,
    ) -> unique_ptr_204b {
        let na = Self::__node_alloc::<allocator_0ea3>(this);
        let mut h = unique_ptr_204b::new_T_T_176(
            allocator_traits::<allocator_0ea3>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_0ea3>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1eba(unique_ptr_204b::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_204b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_4bb4___emplace_unique_b9af_Lambda_1078 {
    #[inline]
    pub unsafe fn call_void_ptr_ref(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) -> pair<__tree_iterator_72c6, bool> {
        let mut parts = __tree_4bb4::__Cr___find_equal_T_1944_46ebf((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5fd7>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4bb4::__construct_node_4944((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_4bb4::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_5fd7, __tree_node_base_void_ptr>(
                    unique_ptr_aa5e::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_aa5e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_72c6, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_72c6::new_T(r), inserted)
    }
}

impl __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_i32_usize_ref_const(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, usize>,
    ) -> pair<__tree_iterator_a890, bool> {
        let mut parts = __tree_5b03::__Cr___find_equal_i32_ref_1944_06cab((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_i32_usize_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_5b03::__Cr___construct_node_T_2042_dbad1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_5b03::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_usize_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_9bdb::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_9bdb::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a890, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a890::new_T(r), inserted)
    }
}

impl __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_CcTest_ptr_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
        __args2_3: *mut *mut CcTest,
    ) -> pair<__tree_iterator_7aa8, bool> {
        let mut parts = __tree_0e0f::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0e0f::__construct_node_string_CcTest_ptr((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_0e0f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_204b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_204b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_7aa8, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_7aa8::new_T(r), inserted)
    }
}

impl __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_SymbolInfo_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
        __args2_3: *mut RegexParser_SymbolInfo,
    ) -> pair<__tree_iterator_5673, bool> {
        let mut parts = __tree_70e7::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_70e7::__construct_node_string_ref_SymbolInfo((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_70e7::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_9ce7::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_9ce7::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5673, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5673::new_T(r), inserted)
    }
}

impl __tree_4bb4___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_5fd7_ptr(this: *mut Self, __ptr: *mut __tree_node_5fd7) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_5fd7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5fd7>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_5fd7>>::destroy_3b33(
            *(*this).__alloc_,
            __tree_node_5fd7::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_5fd7>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_5fd7_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_5fd7>(right),
        );
    }
}

impl __tree_70e7___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_98ed_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_98ed_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_ba38>::destroy_pair_const_string_SymbolInfo_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>::__get_value(__ptr),
        );
        allocator_traits::<allocator_ba38>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_98ed_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
            >(right),
        );
    }
}
