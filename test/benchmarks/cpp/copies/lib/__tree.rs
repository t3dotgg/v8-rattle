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
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__memory::allocator::{allocator, allocator_2dd9, allocator_37d1, allocator_c034, allocator_e322};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::{
    __Cr___static_fancy_pointer_cast_T_245_164bf, __Cr___static_fancy_pointer_cast_T_245_ec713,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_473f_6473f, __Cr_unique_ptr_7dd3_27dd3, unique_ptr_305c, unique_ptr_3582, unique_ptr_4e76,
    unique_ptr_fd72,
};
use crate::lib::__tree::{
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_24d07,
    __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_1014f, __Cr___tree_node_c55ed,
    __Cr_op_eq_T_T_e4bd9, __tree_28bb, __tree_28bb___emplace_unique_495c_Lambda_1078,
    __tree_28bb___emplace_unique_495c_Lambda_1090, __tree_28bb___tree_deleter, __tree_2d39,
    __tree_2d39___emplace_unique_string_string_Lambda_1078, __tree_2d39___emplace_unique_string_string_Lambda_1090,
    __tree_4626, __tree_4626___emplace_unique_149b_Lambda_1078, __tree_4626___emplace_unique_149b_Lambda_1090,
    __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078,
    __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090, __tree_4626___tree_deleter, __tree_b5b3,
    __tree_b5b3___copy_assign_tree_Lambda_1656, __tree_b5b3___copy_assign_tree_Lambda_1657,
    __tree_b5b3___copy_construct_tree_Lambda, __tree_b5b3___emplace_unique_d396_Lambda_1078,
    __tree_b5b3___emplace_unique_d396_Lambda_1090, __tree_b5b3___tree_deleter, __tree_const_iterator_6edb,
    __tree_const_iterator_f38d, __tree_e2ee, __tree_e2ee___emplace_unique_4e4b_Lambda_1078,
    __tree_e2ee___emplace_unique_4e4b_Lambda_1090, __tree_e2ee___tree_deleter,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_5fba, __tree_iterator_a382, __tree_iterator_af2b,
    __tree_iterator_c21f, __tree_iterator_d769, __tree_min, __tree_node_base_void_ptr, __tree_node_d867,
    __tree_node_destructor,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_6126, pair_const_string_Counter,
    pair_const_string_CounterStat, pair_const_string_const_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::__map_value_compare_string_7a42;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{
    __value_type, __value_type_const_string_const_string, __value_type_d5ee, __value_type_string_Counter,
    __value_type_string_CounterStat,
};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__memory::construct_at::{
    __construct_at_046e, __construct_at_0d57, __construct_at_1804, __construct_at_4167, __construct_at_7473,
    __construct_at_9fc1, __construct_at_a105, __construct_at_e247,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_cfd3, __try_key_extraction_i32_Lambda_e418, __try_key_extraction_string_Lambda_012d,
    __try_key_extraction_string_Lambda_9672, __try_key_extraction_string_Lambda_c709,
    __try_key_extraction_string_Lambda_eb4d, __try_key_extraction_string_Lambda_fce6,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

impl __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126> {
    #[inline]
    pub unsafe fn ctor_233e(
        this: *mut Self,
        __na: allocator_e322,
        __args: *mut WrapperTypeInfo,
        __args_3: *mut Global<ObjectTemplate>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_e322>::construct_e79d(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_d867 {
    #[inline]
    pub unsafe fn ctor_5618(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_d9da(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat> {
    #[inline]
    pub unsafe fn ctor_907d(
        this: *mut Self,
        __na: allocator_c034,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_c034>::construct_4676(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_3cfa(
        this: *mut Self,
        __na: allocator_c034,
        __args: *const basic_string<i8>,
        __args_3: *mut ComputeStats_CounterStat,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_c034>::construct_377c(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    #[inline]
    pub unsafe fn ctor_4026(this: *mut Self, __na: allocator_2dd9, __args: *const pair_const_string_Counter) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_2dd9>::__Cr_construct_T_T_T_361_83ce3::<Counter>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_10aa(
        this: *mut Self,
        __na: allocator_2dd9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_2dd9>::construct_d7ea(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    #[inline]
    pub unsafe fn ctor_d12e(
        this: *mut Self,
        __na: allocator_37d1,
        __args: *const basic_string<i8>,
        __args_3: *const basic_string<i8>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_pair_const_string_string_ptr(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn ctor_9aec(
        this: *mut Self,
        __na: allocator_37d1,
        __args: *mut basic_string<i8>,
        __args_3: *mut basic_string<i8>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_37d1>::construct_T_T_string_ref_string_ref_361(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __tree_node_destructor<allocator_e322> {
    #[inline]
    pub unsafe fn call___tree_node_1bea_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_e322>::__Cr_destroy_T_T_372_7a123::<*mut WrapperTypeInfo, ObjectTemplate>(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_d5ee, pair_6126>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_e322>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node_d867>> {
    #[inline]
    pub unsafe fn call___tree_node_d867_ptr(this: *mut Self, __p: *mut __tree_node_d867) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node_d867>>::destroy_0780(
                *(*this).__na_,
                __tree_node_d867::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node_d867>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_c034> {
    #[inline]
    pub unsafe fn call___tree_node_3459_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_c034>::destroy_pair_const_string_CounterStat_0(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_CounterStat, pair_const_string_CounterStat>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_c034>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __Cr_op_assign___tree_b5b3_ref_b050a(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_b5b3_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __emplace_unique_d396(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d769, bool> {
        __try_key_extraction_string_Lambda_fce6(
            __tree_b5b3___emplace_unique_d396_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b5b3___emplace_unique_d396_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_array_i8_array_ref_const_1267_11089(
        this: *const Self,
        __key: *const [i8; 17],
    ) -> __tree_const_iterator_f38d {
        let mut parts = Self::__Cr___find_equal_i8_array_ref_const_1437_29711::<17>(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
                this,
            );
        }
        __tree_const_iterator_f38d::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __assign_value_2295(__lhs: *mut pair_const_string_Counter, __rhs: *const pair_const_string_Counter) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda___tree_node_8d61_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        __construct: __tree_b5b3___copy_construct_tree_Lambda,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
        if __src.is_null() {
            return std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
            );
        }
        let mut new_node = __tree_b5b3___copy_construct_tree_Lambda::call_pair_const_string_Counter_ref(
            &raw const __construct,
            __Cr___tree_node_c55ed::<__value_type_string_Counter, pair_const_string_Counter>::__get_value(__src),
        );
        let _new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_3582::new_T_T_176(
            Self::__construct_from_tree_Lambda___tree_node_8d61_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__src).base.base.__left_),
                __construct,
            ),
            __tree_b5b3___tree_deleter::new(this as *mut allocator_2dd9),
        );
        let _left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda___tree_node_8d61_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
            >((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_4e76::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
            __tree_node_base_void_ptr,
        >(unique_ptr_3582::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node_8d61_ptr(
        this: *mut Self,
        __src: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
        Self::__construct_from_tree_Lambda___tree_node_8d61_ptr(
            this,
            __src,
            __tree_b5b3___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda___tree_node_8d61_ptr(
        this: *mut Self,
        __dest: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        __src: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        __assign: __tree_b5b3___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_b5b3___copy_assign_tree_Lambda_1657,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
        if __src.is_null() {
            Self::__Cr_destroy_T_a18d5(this, __dest);
            return std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
            );
        }
        __tree_b5b3___copy_assign_tree_Lambda_1656::call_pair_const_string_Counter_ref(
            &raw const __assign,
            __Cr___tree_node_c55ed::<__value_type_string_Counter, pair_const_string_Counter>::__get_value(__dest),
            __Cr___tree_node_c55ed::<__value_type_string_Counter, pair_const_string_Counter>::__get_value(__src),
        );
        (*__dest).base.__is_black_ = (*__src).base.__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.base.__left_.is_null() {
            (*__dest).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_node_base_void_ptr,
            >(Self::__assign_from_tree_Lambda_Lambda___tree_node_8d61_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__dest).base.base.__left_),
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__src).base.base.__left_),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*__src).base.base.__left_.is_null() {
            let new_left = __tree_b5b3___copy_assign_tree_Lambda_1657::call___tree_node_8d61_ptr(
                &raw const __construct_subtree,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__src).base.base.__left_),
            );
            (*__dest).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_node_base_void_ptr,
            >(new_left);
            (*new_left).base.__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).base.__right_.is_null() {
            (*__dest).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_node_base_void_ptr,
            >(Self::__assign_from_tree_Lambda_Lambda___tree_node_8d61_ptr(
                this,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__dest).base.__right_),
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__src).base.__right_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.__right_.is_null() {
            let new_right = __tree_b5b3___copy_assign_tree_Lambda_1657::call___tree_node_8d61_ptr(
                &raw const __construct_subtree,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >((*__src).base.__right_),
            );
            (*__dest).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_node_base_void_ptr,
            >(new_right);
            (*new_right).base.__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree___tree_node_8d61_ptr(
        this: *mut Self,
        __dest: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        __src: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
        Self::__assign_from_tree_Lambda_Lambda___tree_node_8d61_ptr(
            this,
            __dest,
            __src,
            __tree_b5b3___copy_assign_tree_Lambda_1656 { _empty: 0, _of: std::marker::PhantomData },
            __tree_b5b3___copy_assign_tree_Lambda_1657 { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn __Cr_op_assign___tree_b5b3_ref_d0129(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_string_7a42::__Cr_op_assign_T_04567(
            Self::__Cr_value_comp_675a7(this),
            Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_node_base_void_ptr,
            >(Self::__copy_assign_tree___tree_node_8d61_ptr(
                this,
                Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(this),
                Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(__t),
            ));
        } else {
            *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                __tree_node_base_void_ptr,
            >(Self::__copy_construct_tree___tree_node_8d61_ptr(
                this,
                Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(__t),
            ));
            if !Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(this)
                .is_null()
            {
                (*Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
                    this,
                ))
                .base
                .__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__tree_min((*Self::__end_node(this)).__left_))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }

    pub unsafe fn ctor___tree_b5b3_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator_2dd9>::select_on_container_copy_construction(*Self::__node_alloc_const::<
            allocator_2dd9,
        >(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
            __tree_node_base_void_ptr,
        >(Self::__copy_construct_tree___tree_node_8d61_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(__t),
        ));
        (*Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(this))
            .base
            .__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __move_assign___tree_b5b3_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_destroy_T_a18d5(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
            >((*Self::__end_node(this)).__left_),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_string_7a42::__Cr_op_assign_T_696b5(
            this as *mut __map_value_compare_string_7a42,
            __t as *mut __map_value_compare_string_7a42,
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_ec713::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }

    pub unsafe fn __construct_node_pair_const_string_Counter_ref(
        this: *mut Self,
        __args: *const pair_const_string_Counter,
    ) -> unique_ptr_4e76 {
        let na = Self::__node_alloc::<allocator_2dd9>(this);
        let mut h = unique_ptr_4e76::new_T_T_176(
            allocator_traits::<allocator_2dd9>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_2dd9>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_4167(unique_ptr_4e76::op_deref(&raw const h), *na, __args);
        (*unique_ptr_4e76::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_396d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_4e76 {
        let na = Self::__node_alloc::<allocator_2dd9>(this);
        let mut h = unique_ptr_4e76::new_T_T_176(
            allocator_traits::<allocator_2dd9>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_2dd9>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_9fc1(unique_ptr_4e76::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4e76::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __Cr_dtor_fcf28(this: *mut Self) {
        Self::destroy___tree_node_1bea_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_495c(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global<ObjectTemplate>,
    ) -> pair<__tree_iterator_5fba, bool> {
        __try_key_extraction_cfd3(
            __tree_28bb___emplace_unique_495c_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_28bb___emplace_unique_495c_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_1bea_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    ) {
        __tree_28bb___tree_deleter::call___tree_node_1bea_ptr(
            &mut __tree_28bb___tree_deleter::new(this as *mut allocator_e322),
            __nd,
        );
    }

    pub unsafe fn __construct_node_3cc6(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global<ObjectTemplate>,
    ) -> unique_ptr_305c {
        let na = Self::__node_alloc::<allocator_e322>(this);
        let mut h = unique_ptr_305c::new_T_T_176(
            allocator_traits::<allocator_e322>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_e322>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e247(unique_ptr_305c::op_deref(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_305c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __Cr_dtor_e715b(this: *mut Self) {
        Self::destroy___tree_node_d867_ptr(this, Self::__root::<__tree_node_d867>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_4e4b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a382, bool> {
        __try_key_extraction_i32_Lambda_e418(
            __tree_e2ee___emplace_unique_4e4b_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e2ee___emplace_unique_4e4b_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_d867_ptr(this: *mut Self, __nd: *mut __tree_node_d867) {
        __tree_e2ee___tree_deleter::call___tree_node_d867_ptr(
            &mut __tree_e2ee___tree_deleter::new(this as *mut allocator<__tree_node_d867>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_b8d5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_fd72 {
        let na = Self::__node_alloc::<allocator<__tree_node_d867>>(this);
        let mut h = unique_ptr_fd72::new_T_T_176(
            allocator_traits::<allocator<__tree_node_d867>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator<__tree_node_d867>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_046e(unique_ptr_fd72::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_fd72::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase___tree_const_iterator_6edb(
        this: *mut Self,
        __p: __tree_const_iterator_6edb,
    ) -> __tree_iterator_a382 {
        let np = __tree_const_iterator_6edb::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_d867>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_d867>>(this);
        allocator_traits::<allocator<__tree_node_d867>>::destroy_0780(
            *na,
            __tree_const_iterator_6edb::__Cr_op_deref_const_5e1ef(&raw const __p)
                as *mut pair<i32, BenchmarkReporter_PerFamilyRunReports>,
        );
        allocator_traits::<allocator<__tree_node_d867>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }

    pub unsafe fn __Cr___erase_unique_i32_i32_ref_2222_51c0c(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::__Cr_find_i32_ref_1259_81681(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<i32, BenchmarkReporter_PerFamilyRunReports>, __tree_node_d867>(
            i,
            Self::end::<__tree_node_d867>(this),
        ) {
            return 0;
        }
        Self::erase___tree_const_iterator_6edb(this, __tree_const_iterator_6edb::__Cr_new_T_f762f(i));
        1
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __Cr_dtor_a93c3(this: *mut Self) {
        Self::destroy___tree_node_3459_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_149b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_c21f, bool> {
        __try_key_extraction_string_Lambda_c709(
            __tree_4626___emplace_unique_149b_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_4626___emplace_unique_149b_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_ref_CounterStat(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut ComputeStats_CounterStat,
    ) -> pair<__tree_iterator_c21f, bool> {
        __try_key_extraction_string_Lambda_9672(
            __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_3459_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    ) {
        __tree_4626___tree_deleter::call___tree_node_3459_ptr(
            &mut __tree_4626___tree_deleter::new(this as *mut allocator_c034),
            __nd,
        );
    }

    pub unsafe fn __construct_node_1106(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_7dd3_27dd3 {
        let na = Self::__node_alloc::<allocator_c034>(this);
        let mut h = __Cr_unique_ptr_7dd3_27dd3::new_T_T_176(
            allocator_traits::<allocator_c034>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_c034>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0d57(__Cr_unique_ptr_7dd3_27dd3::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_7dd3_27dd3::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_ref_CounterStat(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut ComputeStats_CounterStat,
    ) -> __Cr_unique_ptr_7dd3_27dd3 {
        let na = Self::__node_alloc::<allocator_c034>(this);
        let mut h = __Cr_unique_ptr_7dd3_27dd3::new_T_T_176(
            allocator_traits::<allocator_c034>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_c034>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_a105(__Cr_unique_ptr_7dd3_27dd3::op_deref(&raw const h), *na, __args, __args_2);
        (*__Cr_unique_ptr_7dd3_27dd3::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_14c6f(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_eb4d(
            __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_24d07 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090_1014f {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        __try_key_extraction_string_Lambda_012d(
            __tree_2d39___emplace_unique_string_string_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_2d39___emplace_unique_string_string_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_7700b(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7473(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args, __args_2);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> __Cr_unique_ptr_473f_6473f {
        let na = Self::__node_alloc::<allocator_37d1>(this);
        let mut h = __Cr_unique_ptr_473f_6473f::new(
            allocator_traits::<allocator_37d1>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_37d1>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1804(__Cr_unique_ptr_473f_6473f::op_deref(&raw const h), *na, __args, __args_2);
        (*__Cr_unique_ptr_473f_6473f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_28bb___emplace_unique_495c_Lambda_1078 {
    #[inline]
    pub unsafe fn call_WrapperTypeInfo_ptr_ref(
        this: *const Self,
        __key: *const *mut WrapperTypeInfo,
        __args2: *mut *mut WrapperTypeInfo,
        __args2_3: *mut Global<ObjectTemplate>,
    ) -> pair<__tree_iterator_5fba, bool> {
        let mut parts = __tree_28bb::__Cr___find_equal_T_1944_fda33((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_28bb::__construct_node_3cc6((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_28bb::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_305c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_305c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5fba, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5fba::new_T(r), inserted)
    }
}

impl __tree_e2ee___emplace_unique_4e4b_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_58b58(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_a382, bool> {
        let mut parts = __tree_e2ee::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d867>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e2ee::__construct_node_b8d5((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_e2ee::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_d867, __tree_node_base_void_ptr>(
                    unique_ptr_fd72::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_fd72::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a382, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a382::new_T(r), inserted)
    }
}

impl __tree_4626___emplace_unique_149b_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_f0d31(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_c21f, bool> {
        let mut parts = __tree_4626::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4626::__construct_node_1106((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_4626::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_7dd3_27dd3::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_7dd3_27dd3::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_c21f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_c21f::new_T(r), inserted)
    }
}

impl __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_CounterStat_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
        __args2_3: *mut ComputeStats_CounterStat,
    ) -> pair<__tree_iterator_c21f, bool> {
        let mut parts = __tree_4626::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4626::__construct_node_string_ref_CounterStat((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_4626::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_7dd3_27dd3::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_7dd3_27dd3::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_c21f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_c21f::new_T(r), inserted)
    }
}

impl __tree_b5b3___emplace_unique_d396_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_3093f(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_d769, bool> {
        let mut parts = __tree_b5b3::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b5b3::__construct_node_396d((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_b5b3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_4e76::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_4e76::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_d769, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_d769::new_T(r), inserted)
    }
}

impl __Cr___tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078_24d07 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_string_ref_const_363fb(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
        __args2_3: *const basic_string<i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts = __tree_2d39::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_7700b(
                (*this).this_,
                __args2,
                __args2_3,
            );
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_string_string_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_string_ref_const_07cfc(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
        __args2_3: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_af2b, bool> {
        let mut parts = __tree_2d39::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_string_string((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_2d39::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_473f_6473f::get(&raw const h)),
            );
            r = __Cr_unique_ptr_473f_6473f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_af2b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_af2b::new_T(r), inserted)
    }
}

impl __tree_28bb___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_1bea_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_1bea_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_e322>::__Cr_destroy_T_T_372_7a123::<*mut WrapperTypeInfo, ObjectTemplate>(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_d5ee, pair_6126>::__get_value(__ptr),
        );
        allocator_traits::<allocator_e322>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_1bea_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
            >(right),
        );
    }
}

impl __tree_e2ee___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_d867_ptr(this: *mut Self, __ptr: *mut __tree_node_d867) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_d867_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d867>(
                (*__ptr).base.base.__left_,
            ),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator<__tree_node_d867>>::destroy_0780(
            *(*this).__alloc_,
            __tree_node_d867::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node_d867>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_d867_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_d867>(right),
        );
    }
}

impl __tree_4626___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_3459_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_3459_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_c034>::destroy_pair_const_string_CounterStat_0(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_CounterStat, pair_const_string_CounterStat>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_c034>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_3459_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_CounterStat, pair_const_string_CounterStat>,
            >(right),
        );
    }
}

impl __tree_b5b3___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_pair_const_string_Counter_ref(
        this: *const Self,
        __val: *const pair_const_string_Counter,
    ) -> unique_ptr_4e76 {
        __tree_b5b3::__construct_node_pair_const_string_Counter_ref((*this).this_, __val)
    }
}

impl __tree_b5b3___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call_pair_const_string_Counter_ref(
        this: *const Self,
        __lhs: *mut pair_const_string_Counter,
        __rhs: *const pair_const_string_Counter,
    ) {
        __tree_b5b3::__assign_value_2295(__lhs, __rhs);
    }
}

impl __tree_b5b3___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call___tree_node_8d61_ptr(
        this: *const Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    ) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
        __tree_b5b3::__copy_construct_tree___tree_node_8d61_ptr((*this).this_, __nd)
    }
}
