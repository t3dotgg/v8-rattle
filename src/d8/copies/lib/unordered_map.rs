// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_script::Module;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{
    __hash_iterator_d1f7, __hash_table_0933, __hash_table_302c, __hash_table_67aa, __hash_table_ac44,
};
use crate::lib::__memory::shared_ptr::weak_ptr;
use crate::lib::__utility::pair::{pair_const_Global_Module_string, pair_d90b, pair_ebad};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_map::{
    __hash_map_iterator, __unordered_map_equal_Global_Module_2dee, unordered_map_TaskRunner_ptr_f88f,
    unordered_map_string_Counter_ptr, unordered_map_string_f64, unordered_map_string_string,
};
use crate::src::d8::copies::lib::__hash_table::__hash_table_bf6b;
use crate::src::d8::d8::{Counter, ModuleEmbedderData_ModuleGlobalHash};
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Global_Module_1eb4 {
    pub __hash_: ModuleEmbedderData_ModuleGlobalHash,
}

impl __unordered_map_hasher_Global_Module_1eb4 {
    #[inline]
    pub unsafe fn new(__h: ModuleEmbedderData_ModuleGlobalHash) -> Self { Self { __hash_: __h } }

    #[inline]
    pub unsafe fn call(self, __x: *const Global<Module>) -> usize { self.__hash_.call(__x) }
}

impl __unordered_map_equal_Global_Module_2dee {
    #[inline]
    pub unsafe fn call_pair_const_Global_Module_string_ref(
        self,
        __x: *const pair_const_Global_Module_string,
        __y: *const Global<Module>,
    ) -> bool {
        __Cr_equal_to_7c429::<Global<Module>> { _empty: 0, _of: std::marker::PhantomData }
            .call_Global_Module_ref(&raw const (*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Global_Module_f4b6 {
    pub __table_: __hash_table_bf6b,
}

impl unordered_map_Global_Module_f4b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bf6b::dtor(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator<__hash_iterator_d1f7> {
        __hash_map_iterator::<__hash_iterator_d1f7>::new_T(__hash_table_bf6b::end(&raw mut (*this).__table_))
    }

    #[inline]
    pub unsafe fn insert_pair_Global_Module_string_0(
        this: *mut Self,
        __x: *mut pair_const_Global_Module_string,
    ) -> pair_d90b {
        pair_d90b::__Cr_new_T_185_9f4a5(__hash_table_bf6b::__emplace_unique_pair_Global_Module_string(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const Global<Module>) -> usize {
        __hash_table_bf6b::__erase_unique_Global_Module(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Global<Module>) -> __hash_map_iterator<__hash_iterator_d1f7> {
        __hash_map_iterator::<__hash_iterator_d1f7>::new_T(__hash_table_bf6b::find_Global_Module(
            &raw mut (*this).__table_,
            __k,
        ))
    }

    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: ModuleEmbedderData_ModuleGlobalHash,
        __eql: __Cr_equal_to_7c429<Global<Module>>,
    ) {
        (*this).__table_ = __hash_table_bf6b::new(
            &__unordered_map_hasher_Global_Module_1eb4::new(__hf),
            &__unordered_map_equal_Global_Module_2dee::new_T(__eql),
        );
        __hash_table_bf6b::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn emplace_string_ref_string_ref(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const basic_string<i8>,
    ) -> pair_ebad {
        pair_ebad::__Cr_new_T_185_9f4a5(__hash_table_67aa::__emplace_unique_string_ref_string_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_7b502(this: *mut Self) { __hash_table_67aa::__Cr_clear_add2c(&raw mut (*this).__table_); }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn __Cr_clear_4ed3c(this: *mut Self) { __hash_table_302c::__Cr_clear_e2d99(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_string_ref_66a84(this: *mut Self, __k: *mut basic_string<i8>) -> *mut *mut Counter {
        &raw mut (*__hash_table_302c::__emplace_unique_64c2(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_f64 {
    pub unsafe fn __Cr_op_index_string_ref_e26dc(this: *mut Self, __k: *mut basic_string<i8>) -> *mut f64 {
        &raw mut (*__hash_table_ac44::__emplace_unique_955e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_TaskRunner_ptr_f88f {
    pub unsafe fn op_index_TaskRunner_ptr_ref(
        this: *mut Self,
        __k: *mut *mut TaskRunner,
    ) -> *mut weak_ptr<DelayedTasksPlatform_DelayedTaskRunner> {
        &raw mut (*__hash_table_0933::__emplace_unique_24fe(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut TaskRunner>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
