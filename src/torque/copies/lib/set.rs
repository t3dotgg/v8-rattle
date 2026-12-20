// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_CppInclude_ab2b, __tree_SourceId_020c, __tree_a362,
    __tree_const_Item_ptr_9199, __tree_const_Type_ptr_5ef6, __tree_const_iterator_78d3,
    __tree_const_iterator_CppInclude_d6fb, __tree_const_iterator_SourceId_0310,
    __tree_const_iterator_const_Item_ptr_8a12, __tree_const_iterator_const_Type_ptr_01d5,
    __tree_const_iterator_string_3d7e, __tree_node_string_void_ptr, __tree_string_f36e,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::{
    set_CppInclude, set_SourceId, set_const_Item_ptr, set_const_Type_ptr_TypeLess, set_pair_TorqueMacro_ptr_SourceId,
    set_string,
};
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::equal::equal_25cc;
use crate::src::torque::declarable::TorqueMacro;
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

impl rt::Destroy for set_const_Item_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_const_Item_ptr) { set_const_Item_ptr::__Cr_dtor_335df(this) }
}

impl rt::Destroy for set_const_Type_ptr_TypeLess {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_const_Type_ptr_TypeLess) { set_const_Type_ptr_TypeLess::__Cr_dtor_335df(this) }
}

impl rt::Destroy for set_pair_TorqueMacro_ptr_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_pair_TorqueMacro_ptr_SourceId) {
        set_pair_TorqueMacro_ptr_SourceId::__Cr_dtor_335df(this)
    }
}

impl rt::Destroy for set_CppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_CppInclude) { set_CppInclude::__Cr_dtor_38c4e(this) }
}

impl rt::Destroy for set_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_SourceId) { set_SourceId::__Cr_dtor_e3105(this) }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn ctor_set_const_Type_ptr_TypeLess_ref(this: *mut Self, __s: *const Self) {
        __tree_const_Type_ptr_5ef6::ctor___tree_const_Type_ptr_5ef6_ref(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_const_Type_ptr(
        this: *mut Self,
        __il: initializer_list<*const Type>,
        __comp: TypeLess,
    ) {
        __tree_const_Type_ptr_5ef6::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);

        Self::insert_const_Type_ptr_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __Cr_insert_Type_ptr_ref_b53f6(
        this: *mut Self,
        __v: *const *const Type,
    ) -> pair<__tree_const_iterator_const_Type_ptr_01d5, bool> {
        pair::<__tree_const_iterator_const_Type_ptr_01d5, bool>::__Cr_new_T_185_989d9(
            __tree_const_Type_ptr_5ef6::__emplace_unique_Type_ptr_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_const_Type_ptr_ptr(this: *mut Self, __first: *const *const Type, __last: *const *const Type) {
        __tree_const_Type_ptr_5ef6::__insert_range_unique_9b15(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_insert_Type_ptr_ref_d455c(
        this: *mut Self,
        __v: *mut *const Type,
    ) -> pair<__tree_const_iterator_const_Type_ptr_01d5, bool> {
        pair::<__tree_const_iterator_const_Type_ptr_01d5, bool>::__Cr_new_T_185_989d9(
            __tree_const_Type_ptr_5ef6::__emplace_unique_const_Type_ptr(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase___tree_const_iterator_const_Type_ptr_01d5(
        this: *mut Self,
        __p: __tree_const_iterator_const_Type_ptr_01d5,
    ) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_iterator_const_Type_ptr_01d5::__Cr_new_T_f762f(
            __tree_const_Type_ptr_5ef6::erase___tree_const_iterator_const_Type_ptr_01d5(&raw mut (*this).__tree_, __p),
        )
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_string_less_string_ref_de157(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
        __comp: __Cr_less_755af<basic_string<i8>>,
    ) {
        __tree_string_f36e::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);

        Self::__Cr_insert_const_string_ptr_string_ptr_string_ptr_783_88fcd(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __Cr_insert_string_ref_f2ea3(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> pair<__tree_const_iterator_string_3d7e, bool> {
        pair::<__tree_const_iterator_string_3d7e, bool>::__Cr_new_T_185_989d9(
            __tree_string_f36e::__Cr___emplace_unique_string_ref_string_ref_1076_30f2d(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_const_string_ptr_string_ptr_string_ptr_783_88fcd(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        __tree_string_f36e::__insert_range_unique_const_string_ptr_2494(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_insert_string_ref_7deed(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> pair<__tree_const_iterator_string_3d7e, bool> {
        pair::<__tree_const_iterator_string_3d7e, bool>::__Cr_new_T_185_989d9(
            __tree_string_f36e::__Cr___emplace_unique_string_string_ref_1076_7f4bc(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_e38d4(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_find_string_string_ref_const_1267_a05b9(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const basic_string<i8>) -> bool {
        __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            Self::__Cr_find_string_ref_const_e38d4(this, __k),
            Self::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(this),
        )
    }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn __Cr_dtor_38c4e(this: *mut Self) {
        __tree_CppInclude_ab2b::__Cr_dtor_ee831(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn insert_CppInclude_ref(
        this: *mut Self,
        __v: *mut CppInclude,
    ) -> pair<__tree_const_iterator_CppInclude_d6fb, bool> {
        pair::<__tree_const_iterator_CppInclude_d6fb, bool>::__Cr_new_T_185_989d9(
            __tree_CppInclude_ab2b::__emplace_unique_CppInclude(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn insert_pair_TorqueMacro_ptr_SourceId_ref(
        this: *mut Self,
        __v: *const pair<*mut TorqueMacro, SourceId>,
    ) -> pair<__tree_const_iterator_78d3, bool> {
        pair::<__tree_const_iterator_78d3, bool>::__Cr_new_T_185_989d9(__tree_a362::__emplace_unique_cdd6(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn __Cr_insert_SourceId_ref_5ea2a(
        this: *mut Self,
        __v: *const SourceId,
    ) -> pair<__tree_const_iterator_SourceId_0310, bool> {
        pair::<__tree_const_iterator_SourceId_0310, bool>::__Cr_new_T_185_989d9(
            __tree_SourceId_020c::__emplace_unique_SourceId_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_SourceId_ref_42a83(
        this: *mut Self,
        __v: *mut SourceId,
    ) -> pair<__tree_const_iterator_SourceId_0310, bool> {
        pair::<__tree_const_iterator_SourceId_0310, bool>::__Cr_new_T_185_989d9(
            __tree_SourceId_020c::__emplace_unique_SourceId(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn count_SourceId_ref(this: *const Self, __k: *const SourceId) -> usize {
        __tree_SourceId_020c::__count_unique_SourceId(&raw const (*this).__tree_, __k)
    }
}

impl set_const_Item_ptr {
    #[inline]
    pub unsafe fn insert_Item_ptr_ref(
        this: *mut Self,
        __v: *mut *const Item,
    ) -> pair<__tree_const_iterator_const_Item_ptr_8a12, bool> {
        pair::<__tree_const_iterator_const_Item_ptr_8a12, bool>::__Cr_new_T_185_989d9(
            __tree_const_Item_ptr_9199::__emplace_unique_const_Item_ptr(&raw mut (*this).__tree_, __v),
        )
    }
}

#[inline]
pub unsafe fn op_eq_const_Type_ptr_2b8f(
    __x: *const set_const_Type_ptr_TypeLess,
    __y: *const set_const_Type_ptr_TypeLess,
) -> bool {
    set_const_Type_ptr_TypeLess::__Cr_size_const_35003(__x) == set_const_Type_ptr_TypeLess::__Cr_size_const_35003(__y)
        && equal_25cc(
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                __x,
            ),
            set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*const Type, *const Type>>(__x),
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                __y,
            ),
        )
}
