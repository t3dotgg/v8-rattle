//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::copies::lib::__iterator::distance::distance_a984;
use crate::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_allocator_usize_fa74;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__hash_table::__hash_const_iterator___hash_node_usize_void_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_MemoryRegion_ptr, __wrap_iter_SharedLibraryAddress_ptr, __wrap_iter_usize_ptr,
};
use crate::lib::__memory::allocate_at_least::__allocate_at_least_allocator_usize_0813;
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_MemoryRegion, allocator_traits_allocator_SharedLibraryAddress,
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string, allocator_traits_allocator_usize,
};
use crate::lib::__memory::pointer_traits::{
    __to_address_MemoryRegion, __to_address_SharedLibraryAddress, __to_address_pair_string_string, __to_address_string,
    __to_address_usize,
};
use crate::lib::__split_buffer::{
    __split_buffer_42a4, __split_buffer_MemoryRegion_1d53, __split_buffer_size_layout_1e79,
    __split_buffer_size_layout_4cbd, __split_buffer_size_layout_9e88, __split_buffer_usize_3b9e,
};
use crate::lib::__utility::exception_guard::{
    __exception_guard_noexceptions___destroy_vector, __make_exception_guard___destroy_vector,
};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::layout::{
    __vector_layout_3c0c, __vector_layout_MemoryRegion_e210, __vector_layout_b587,
    __vector_layout_string_allocator_string, __vector_layout_usize_allocator_usize,
};
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_string {
    pub __layout_: __vector_layout_3c0c,
}

impl rt::Destroy for vector_pair_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_string) { vector_pair_string_string::__Cr_dtor_d083d(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_string {
    pub __layout_: __vector_layout_string_allocator_string,
}

impl rt::Destroy for vector_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_string) { vector_string::__Cr_dtor_81355(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_usize {
    pub __layout_: __vector_layout_usize_allocator_usize,
}

impl rt::Destroy for vector_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_usize) { vector_usize::__Cr_dtor_6b8e3(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MemoryRegion {
    pub __layout_: __vector_layout_MemoryRegion_e210,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SharedLibraryAddress {
    pub __layout_: __vector_layout_b587,
}

impl rt::Destroy for vector_SharedLibraryAddress {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SharedLibraryAddress) { vector_SharedLibraryAddress::dtor(this) }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_new_ed013() -> Self {
        Self { __layout_: __vector_layout_usize_allocator_usize::__Cr_new_d66ef() }
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_MemoryRegion_e210::new() } }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_b587::new() } }
}

impl vector_usize {
    #[inline]
    pub unsafe fn ctor_3cc6(
        this: *mut Self,
        __first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
        __last: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    ) {
        (*this).__layout_ = __vector_layout_usize_allocator_usize::__Cr_new_d66ef();
        let n = distance_a984(__first, __last) as usize;
        Self::__init_with_size_5327(this, __first, __last, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_string___destroy_vector {
    pub __vec_: *mut vector_pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_string___destroy_vector {
    pub __vec_: *mut vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_usize___destroy_vector {
    pub __vec_: *mut vector_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MemoryRegion___destroy_vector {
    pub __vec_: *mut vector_MemoryRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SharedLibraryAddress___destroy_vector {
    pub __vec_: *mut vector_SharedLibraryAddress,
}

impl vector_pair_string_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_new_vector_pair_string_string_ref_ec918(__vec: *mut vector_pair_string_string) -> Self {
        Self { __vec_: __vec }
    }
}

impl vector_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_new_vector_string_ref_5adf5(__vec: *mut vector_string) -> Self { Self { __vec_: __vec } }
}

impl vector_usize___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_new_vector_usize_ref_4f548(__vec: *mut vector_usize) -> Self { Self { __vec_: __vec } }

    #[inline]
    pub unsafe fn __Cr_new_vector_usize_ref_a3f39(__vec: *mut vector_usize) -> Self { Self { __vec_: __vec } }
}

impl vector_MemoryRegion___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_MemoryRegion) -> Self { Self { __vec_: __vec } }
}

impl vector_SharedLibraryAddress___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_SharedLibraryAddress) -> Self { Self { __vec_: __vec } }
}

impl vector_pair_string_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_51fb6(this: *mut Self) {
        if !__vector_layout_3c0c::__Cr___begin_ptr_c3423(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_string_string::__Cr_clear_cca5c((*this).__vec_);
            allocator_traits_allocator_pair_string_string::__Cr_deallocate_allocator_pair_string_string_ref_pair_string_st_bac65(__vector_layout_3c0c::__Cr___alloc_aef84(&raw mut (*(*this).__vec_).__layout_), __vector_layout_3c0c::__Cr___begin_ptr_c3423(&raw mut (*(*this).__vec_).__layout_), vector_pair_string_string::__Cr_capacity_const_48a6d((*this).__vec_));
        }
    }
}

impl vector_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5d0fe(this: *mut Self) {
        if !__vector_layout_string_allocator_string::__Cr___begin_ptr_c23b3(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            vector_string::__Cr_clear_34037((*this).__vec_);
            allocator_traits_allocator_string::__Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
                __vector_layout_string_allocator_string::__Cr___alloc_a3d42(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_string_allocator_string::__Cr___begin_ptr_c23b3(&raw mut (*(*this).__vec_).__layout_),
                vector_string::__Cr_capacity_const_9c2f2((*this).__vec_),
            );
        }
    }
}

impl vector_usize___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_75097(this: *mut Self) {
        if !__vector_layout_usize_allocator_usize::__Cr___begin_ptr_67342(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            vector_usize::__Cr_clear_64e73((*this).__vec_);
            allocator_traits_allocator_usize::__Cr_deallocate_allocator_usize_ref_usize_ptr_usize_8cbd5(
                __vector_layout_usize_allocator_usize::__Cr___alloc_2c8c1(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_usize_allocator_usize::__Cr___begin_ptr_67342(&raw mut (*(*this).__vec_).__layout_),
                vector_usize::__Cr_capacity_const_97633((*this).__vec_),
            );
        }
    }
}

impl vector_MemoryRegion___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_MemoryRegion_e210::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_MemoryRegion::clear((*this).__vec_);
            allocator_traits_allocator_MemoryRegion::deallocate(
                __vector_layout_MemoryRegion_e210::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_MemoryRegion_e210::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_MemoryRegion::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SharedLibraryAddress___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_b587::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SharedLibraryAddress::clear((*this).__vec_);
            allocator_traits_allocator_SharedLibraryAddress::deallocate(
                __vector_layout_b587::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b587::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SharedLibraryAddress::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_d083d(this: *mut Self) {
        vector_pair_string_string___destroy_vector::__Cr_call_51fb6(
            &mut vector_pair_string_string___destroy_vector::__Cr_new_vector_pair_string_string_ref_ec918(this),
        );
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_dtor_81355(this: *mut Self) {
        vector_string___destroy_vector::__Cr_call_5d0fe(
            &mut vector_string___destroy_vector::__Cr_new_vector_string_ref_5adf5(this),
        );
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_6b8e3(this: *mut Self) {
        vector_usize___destroy_vector::__Cr_call_75097(
            &mut vector_usize___destroy_vector::__Cr_new_vector_usize_ref_4f548(this),
        );
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_MemoryRegion___destroy_vector::call(&mut vector_MemoryRegion___destroy_vector::new(this));
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SharedLibraryAddress___destroy_vector::call(&mut vector_SharedLibraryAddress___destroy_vector::new(
            this,
        ));
    }
}

impl vector_usize {
    //
    // Iterators
    //
    #[inline]
    pub unsafe fn __Cr_begin_0d1a4(this: *mut Self) -> __wrap_iter_usize_ptr {
        Self::__Cr___make_iter_usize_ptr_5a84e(
            this,
            Self::__Cr___add_alignment_assumption_usize_ptr_0_usize_ptr_821_72da4(
                __vector_layout_usize_allocator_usize::__Cr___begin_ptr_20d14(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MemoryRegion_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_MemoryRegion_ptr_0(__vector_layout_MemoryRegion_e210::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_end_cc3a1(this: *mut Self) -> __wrap_iter_usize_ptr {
        Self::__Cr___make_iter_usize_ptr_5a84e(
            this,
            Self::__Cr___add_alignment_assumption_usize_ptr_0_usize_ptr_821_72da4(
                __vector_layout_usize_allocator_usize::__Cr___end_ptr_77ebe(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MemoryRegion_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_MemoryRegion_ptr_0(__vector_layout_MemoryRegion_e210::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_SharedLibraryAddress_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_SharedLibraryAddress_ptr_0(__vector_layout_b587::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_string_string {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn __Cr_size_const_df553(this: *const Self) -> usize {
        __vector_layout_3c0c::__Cr___size_const_96b1b(&raw const (*this).__layout_)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_size_const_63bba(this: *const Self) -> usize {
        __vector_layout_string_allocator_string::__Cr___size_const_7225a(&raw const (*this).__layout_)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_size_const_9a6d6(this: *const Self) -> usize {
        __vector_layout_usize_allocator_usize::__Cr___size_const_0ae37(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn __Cr_size_const_9308f(this: *const Self) -> usize {
        __vector_layout_usize_allocator_usize::__Cr___size_const_31e9e(&raw const (*this).__layout_)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_MemoryRegion_e210::__size(&raw const (*this).__layout_)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_b587::__size(&raw const (*this).__layout_) }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_capacity_const_48a6d(this: *const Self) -> usize {
        __vector_layout_3c0c::__Cr___capacity_const_9b281(&raw const (*this).__layout_)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_capacity_const_9c2f2(this: *const Self) -> usize {
        __vector_layout_string_allocator_string::__Cr___capacity_const_1faed(&raw const (*this).__layout_)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_capacity_const_95a47(this: *const Self) -> usize {
        __vector_layout_usize_allocator_usize::__Cr___capacity_const_f3804(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn __Cr_capacity_const_97633(this: *const Self) -> usize {
        __vector_layout_usize_allocator_usize::__Cr___capacity_const_7aef1(&raw const (*this).__layout_)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_MemoryRegion_e210::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_b587::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_empty_const_71c0d(this: *const Self) -> bool {
        __vector_layout_usize_allocator_usize::__Cr___empty_const_a81d0(&raw const (*this).__layout_)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_MemoryRegion_e210::__empty(&raw const (*this).__layout_)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_b587::__empty(&raw const (*this).__layout_) }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_max_size_const_934e7(this: *const Self) -> usize {
        allocator_traits_allocator_usize::__Cr_max_size_allocator_usize_0_allocator_usize_ref_385_74101(
            *__vector_layout_usize_allocator_usize::__Cr___alloc_const_d7259(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_MemoryRegion::max_size_allocator_MemoryRegion_0(
            *__vector_layout_MemoryRegion_e210::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_SharedLibraryAddress::max_size_allocator_SharedLibraryAddress_0(
            *__vector_layout_b587::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_usize {
    //
    // element access
    //
    #[inline]
    pub unsafe fn __Cr_op_index_usize_9ebea(this: *mut Self, __n: usize) -> *mut usize {
        rt::check!(
            __n < Self::__Cr_size_const_9a6d6(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_usize_allocator_usize::__Cr___begin_ptr_20d14(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MemoryRegion {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_MemoryRegion_e210::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_back_90a77(this: *mut Self) -> *mut usize {
        rt::check!(
            !Self::__Cr_empty_const_71c0d(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::__Cr_end_cc3a1(this).__Cr_op_index_isize_const_2c629(-1)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut OS_SharedLibraryAddress {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_push_back_usize_ref_dd770(this: *mut Self, __x: *const usize) {
        Self::__Cr_emplace_back_usize_ref_usize_ref_1084_419a7(this, __x);
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut MemoryRegion) { Self::emplace_back_MemoryRegion(this, __x); }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_usize_ref_usize_ref_473_ad8ad(
        this: *mut Self,
        __args: *const usize,
    ) {
        let mut tx = vector_usize__ConstructTransaction::__Cr_new_vector_usize_ref_usize_fc87b(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_usize::__Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_d73a9(*__vector_layout_usize_allocator_usize::__Cr___alloc_efdec(&raw mut (*this).__layout_), __to_address_usize(tx.__pos_), *__args);
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_MemoryRegion(this: *mut Self, __args: *mut MemoryRegion) {
        let mut tx = vector_MemoryRegion__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_MemoryRegion::construct_MemoryRegion_MemoryRegion_0(
            *__vector_layout_MemoryRegion_e210::__alloc(&raw mut (*this).__layout_),
            __to_address_MemoryRegion(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_i8_array_ref_usize_ref_usize_ref(
        this: *mut Self,
        __args: *const [i8; 128],
        __args_2: *mut usize,
        __args_3: *const usize,
    ) {
        let mut tx = vector_SharedLibraryAddress__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_SharedLibraryAddress::construct_fe17(
            *__vector_layout_b587::__alloc(&raw mut (*this).__layout_),
            __to_address_SharedLibraryAddress(tx.__pos_),
            __args,
            __args_2,
            __args_3,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::__Cr_empty_const_71c0d(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(
            this,
            __vector_layout_usize_allocator_usize::__Cr___end_ptr_77ebe(&raw mut (*this).__layout_).sub(1),
        );
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_clear_cca5c(this: *mut Self) {
        let old_size = Self::__Cr_size_const_df553(this);
        Self::__Cr___base_destruct_at_end_pair_string_string_ptr_bcaae(
            this,
            __vector_layout_3c0c::__Cr___begin_ptr_c3423(&raw mut (*this).__layout_),
        );
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_clear_34037(this: *mut Self) {
        let old_size = Self::__Cr_size_const_63bba(this);
        Self::__Cr___base_destruct_at_end_string_ptr_f3cce(
            this,
            __vector_layout_string_allocator_string::__Cr___begin_ptr_c23b3(&raw mut (*this).__layout_),
        );
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_clear_64e73(this: *mut Self) {
        let old_size = Self::__Cr_size_const_9308f(this);
        Self::__Cr___base_destruct_at_end_usize_ptr_2eea2(
            this,
            __vector_layout_usize_allocator_usize::__Cr___begin_ptr_67342(&raw mut (*this).__layout_),
        );
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_MemoryRegion_e210::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_b587::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr___vallocate_usize_c4227(this: *mut Self, __n: usize) {
        if __n > Self::__Cr_max_size_const_934e7(this) {
            Self::__Cr___throw_length_error_9bef6();
        }
        let allocation = __allocate_at_least_allocator_usize_0813(
            __vector_layout_usize_allocator_usize::__Cr___alloc_efdec(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_usize_allocator_usize::__Cr___set_layout_usize_ptr_usize_usize_ba69d(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_5327(
        this: *mut Self,
        __first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
        __last: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions___destroy_vector);
        __make_exception_guard___destroy_vector(
            &raw mut guard,
            vector_usize___destroy_vector::__Cr_new_vector_usize_ref_a3f39(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_c4227(this, __n);
            Self::__construct_at_end_cdd5(this, __first, __last, __n);
        }
        __exception_guard_noexceptions___destroy_vector::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___make_iter_usize_ptr_5a84e(this: *mut Self, __p: *mut usize) -> __wrap_iter_usize_ptr {
        __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(__p)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut MemoryRegion) -> __wrap_iter_MemoryRegion_ptr {
        __wrap_iter_MemoryRegion_ptr::new(__p)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut OS_SharedLibraryAddress,
    ) -> __wrap_iter_SharedLibraryAddress_ptr {
        __wrap_iter_SharedLibraryAddress_ptr::new(__p)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut usize) {
        let old_size = Self::__Cr_size_const_9a6d6(this);
        Self::__Cr___base_destruct_at_end_usize_ptr_d1fa1(this, __new_last);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_string_string__ConstructTransaction {
    pub __v_: *mut vector_pair_string_string,
    pub __pos_: *mut pair_string_string,
    pub __new_end_: *const pair_string_string,
}

impl rt::Destroy for vector_pair_string_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_string__ConstructTransaction) {
        vector_pair_string_string__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_string__ConstructTransaction {
    pub __v_: *mut vector_string,
    pub __pos_: *mut string,
    pub __new_end_: *const string,
}

impl rt::Destroy for vector_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_string__ConstructTransaction) {
        vector_string__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_usize__ConstructTransaction {
    pub __v_: *mut vector_usize,
    pub __pos_: *mut usize,
    pub __new_end_: *const usize,
}

impl rt::Destroy for vector_usize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_usize__ConstructTransaction) { vector_usize__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MemoryRegion__ConstructTransaction {
    pub __v_: *mut vector_MemoryRegion,
    pub __pos_: *mut MemoryRegion,
    pub __new_end_: *const MemoryRegion,
}

impl rt::Destroy for vector_MemoryRegion__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MemoryRegion__ConstructTransaction) {
        vector_MemoryRegion__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SharedLibraryAddress__ConstructTransaction {
    pub __v_: *mut vector_SharedLibraryAddress,
    pub __pos_: *mut OS_SharedLibraryAddress,
    pub __new_end_: *const OS_SharedLibraryAddress,
}

impl rt::Destroy for vector_SharedLibraryAddress__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SharedLibraryAddress__ConstructTransaction) {
        vector_SharedLibraryAddress__ConstructTransaction::dtor(this)
    }
}

impl vector_usize__ConstructTransaction {
    #[inline]
    pub unsafe fn __Cr_new_vector_usize_ref_usize_fc87b(__v: *mut vector_usize, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_usize_allocator_usize::__Cr___end_ptr_77ebe(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<usize>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_MemoryRegion__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_MemoryRegion, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_MemoryRegion_e210::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<MemoryRegion>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_SharedLibraryAddress__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_SharedLibraryAddress, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_b587::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<OS_SharedLibraryAddress>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_pair_string_string__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_3c0c::__Cr___set_bound_using_pointer_pair_string_string_ptr_9ff18(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const pair_string_string != (*this).__new_end_ {}
    }
}

impl vector_string__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_string_allocator_string::__Cr___set_bound_using_pointer_string_ptr_bf539(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const string != (*this).__new_end_ {}
    }
}

impl vector_usize__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_usize_allocator_usize::__Cr___set_bound_using_pointer_usize_ptr_64cfc(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const usize != (*this).__new_end_ {}
    }
}

impl vector_MemoryRegion__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_MemoryRegion_e210::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const MemoryRegion != (*this).__new_end_ {}
    }
}

impl vector_SharedLibraryAddress__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_b587::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const OS_SharedLibraryAddress != (*this).__new_end_ {}
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_pair_string_string_ptr_bcaae(
        this: *mut Self,
        __new_last: *mut pair_string_string,
    ) {
        let mut soon_to_be_end = __vector_layout_3c0c::__Cr___end_ptr_f45b8(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_pair_string_string::__Cr_destroy_pair_string_string_0_allocator_pair_string_string_ref_pair_string_st_360b4(*__vector_layout_3c0c::__Cr___alloc_aef84(&raw mut (*this).__layout_), __to_address_pair_string_string(soon_to_be_end));
        }
        __vector_layout_3c0c::__Cr___set_bound_using_pointer_pair_string_string_ptr_9ff18(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_string_ptr_f3cce(this: *mut Self, __new_last: *mut string) {
        let mut soon_to_be_end =
            __vector_layout_string_allocator_string::__Cr___end_ptr_31700(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
                *__vector_layout_string_allocator_string::__Cr___alloc_a3d42(&raw mut (*this).__layout_),
                __to_address_string(soon_to_be_end),
            );
        }
        __vector_layout_string_allocator_string::__Cr___set_bound_using_pointer_string_ptr_bf539(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_usize_ptr_d1fa1(this: *mut Self, __new_last: *mut usize) {
        let mut soon_to_be_end =
            __vector_layout_usize_allocator_usize::__Cr___end_ptr_77ebe(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_usize_allocator_usize::__Cr___set_bound_using_pointer_usize_ptr_23d7a(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_usize_ptr_2eea2(this: *mut Self, __new_last: *mut usize) {
        let mut soon_to_be_end =
            __vector_layout_usize_allocator_usize::__Cr___end_ptr_7917f(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_usize_allocator_usize::__Cr___set_bound_using_pointer_usize_ptr_64cfc(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut MemoryRegion) {
        let mut soon_to_be_end = __vector_layout_MemoryRegion_e210::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_MemoryRegion_e210::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut OS_SharedLibraryAddress) {
        let mut soon_to_be_end = __vector_layout_b587::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_SharedLibraryAddress::destroy_SharedLibraryAddress_0(
                *__vector_layout_b587::__alloc(&raw mut (*this).__layout_),
                __to_address_SharedLibraryAddress(soon_to_be_end),
            );
        }
        __vector_layout_b587::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr___throw_length_error_9bef6() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr___add_alignment_assumption_usize_ptr_0_usize_ptr_821_72da4(__p: *mut usize) -> *mut usize { __p }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __add_alignment_assumption_MemoryRegion_ptr_0(__p: *mut MemoryRegion) -> *mut MemoryRegion { __p }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __add_alignment_assumption_SharedLibraryAddress_ptr_0(
        __p: *mut OS_SharedLibraryAddress,
    ) -> *mut OS_SharedLibraryAddress {
        __p
    }
}

impl vector_usize {
    //  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __Cr___recommend_usize_const_892f4(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::__Cr_max_size_const_934e7(this);
        if __new_size > ms {
            Self::__Cr___throw_length_error_9bef6();
        }
        let cap = Self::__Cr_capacity_const_95a47(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __construct_at_end_cdd5(
        this: *mut Self,
        __first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
        __last: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = vector_usize__ConstructTransaction::__Cr_new_vector_usize_ref_usize_fc87b(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_usize_fa74(
            __vector_layout_usize_allocator_usize::__Cr___alloc_efdec(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn new_vector_usize_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __vector_layout_usize_allocator_usize::new___vector_layout_usize_allocator_usize_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::__Cr_capacity_const_95a47(this) {
            if __n > Self::__Cr_max_size_const_934e7(this) {
                Self::__Cr___throw_length_error_9bef6();
            }
            let mut v = rt::room!(__split_buffer_usize_3b9e);
            __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
                &raw mut v,
                __n,
                Self::__Cr_size_const_9a6d6(this),
                *__vector_layout_usize_allocator_usize::__Cr___alloc_efdec(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            __vector_layout_usize_allocator_usize::__Cr___relocate___split_buffer_usize_3b9e_ref_de451(
                &raw mut (*this).__layout_,
                &raw mut v,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_slow_path_usize_ref_usize_ref_1053_36652(
        this: *mut Self,
        __args: *const usize,
    ) -> *mut usize {
        let mut v = rt::room!(__split_buffer_usize_3b9e);
        __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
            &raw mut v,
            Self::__Cr___recommend_usize_const_892f4(this, Self::__Cr_size_const_9a6d6(this).wrapping_add(1)),
            Self::__Cr_size_const_9a6d6(this),
            *__vector_layout_usize_allocator_usize::__Cr___alloc_efdec(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9e88::__Cr_end_33f47(&raw mut v.base);
        allocator_traits_allocator_usize::__Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_d73a9(*__vector_layout_usize_allocator_usize::__Cr___alloc_efdec(&raw mut (*this).__layout_), __to_address_usize(end), *__args);
        end = end.add(1);
        __split_buffer_size_layout_9e88::__Cr___set_sentinel_usize_ptr_9525f(&raw mut v.base, end);
        __vector_layout_usize_allocator_usize::__Cr___relocate___split_buffer_usize_3b9e_ref_de451(
            &raw mut (*this).__layout_,
            &raw mut v,
        );
        end
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_MemoryRegion(
        this: *mut Self,
        __args: *mut MemoryRegion,
    ) -> *mut MemoryRegion {
        let mut v = rt::room!(__split_buffer_MemoryRegion_1d53);
        __split_buffer_MemoryRegion_1d53::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_MemoryRegion_e210::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1e79::end(&raw mut v.base);
        allocator_traits_allocator_MemoryRegion::construct_MemoryRegion_MemoryRegion_0(
            *__vector_layout_MemoryRegion_e210::__alloc(&raw mut (*this).__layout_),
            __to_address_MemoryRegion(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1e79::__set_sentinel(&raw mut v.base, end);
        __vector_layout_MemoryRegion_e210::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_i8_array_ref_usize_ref_usize_ref(
        this: *mut Self,
        __args: *const [i8; 128],
        __args_2: *mut usize,
        __args_3: *const usize,
    ) -> *mut OS_SharedLibraryAddress {
        let mut v = rt::room!(__split_buffer_42a4);
        __split_buffer_42a4::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b587::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4cbd::end(&raw mut v.base);
        allocator_traits_allocator_SharedLibraryAddress::construct_fe17(
            *__vector_layout_b587::__alloc(&raw mut (*this).__layout_),
            __to_address_SharedLibraryAddress(end),
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_4cbd::__set_sentinel(&raw mut v.base, end);
        __vector_layout_b587::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_37bc7(
    __cond: bool,
    __if: vector_usize_emplace_back_usize_ref_Lambda_1088,
    __else: vector_usize_emplace_back_usize_ref_Lambda_1092,
) {
    if __cond {
        vector_usize_emplace_back_usize_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_usize_emplace_back_usize_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_e8e26(
    __cond: bool,
    __if: vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1088,
    __else: vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1092,
) {
    if __cond {
        vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_74d33(
    __cond: bool,
    __if: vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1088,
    __else: vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1092,
) {
    if __cond {
        vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1088::call(&raw const __if);
    } else {
        vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1092::call(&raw const __else);
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn __Cr_emplace_back_usize_ref_usize_ref_1084_419a7(
        this: *mut Self,
        __args: *const usize,
    ) -> *mut usize {
        let mut end = __vector_layout_usize_allocator_usize::__Cr___end_ptr_77ebe(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_37bc7(
            Self::__Cr_size_const_9a6d6(this) != Self::__Cr_capacity_const_95a47(this),
            vector_usize_emplace_back_usize_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_usize_emplace_back_usize_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_usize_allocator_usize::__Cr___set_bound_using_pointer_usize_ptr_23d7a(
            &raw mut (*this).__layout_,
            end,
        );
        Self::__Cr_back_90a77(this)
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn emplace_back_MemoryRegion(this: *mut Self, __args: *mut MemoryRegion) -> *mut MemoryRegion {
        let mut end = __vector_layout_MemoryRegion_e210::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_74d33(
            Self::size(this) != Self::capacity(this),
            vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_MemoryRegion_e210::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn emplace_back_i8_array_ref_usize_ref_usize_ref(
        this: *mut Self,
        __args: *const [i8; 128],
        __args_2: *mut usize,
        __args_3: *const usize,
    ) -> *mut OS_SharedLibraryAddress {
        let mut end = __vector_layout_b587::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_e8e26(
            Self::size(this) != Self::capacity(this),
            vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                __args_2: __args_3,
                this_: this,
                __end: &raw mut end,
            },
            vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                __args_3,
                this_: this,
            },
        );
        __vector_layout_b587::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_usize_emplace_back_usize_ref_Lambda_1088 {
    pub __args: *const usize,
    pub this_: *mut vector_usize,
    pub __end: *mut *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1088 {
    pub __args: *mut MemoryRegion,
    pub this_: *mut vector_MemoryRegion,
    pub __end: *mut *mut MemoryRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1088 {
    pub __args_0: *const [i8; 128],
    pub __args_1: *mut usize,
    pub __args_2: *const usize,
    pub this_: *mut vector_SharedLibraryAddress,
    pub __end: *mut *mut OS_SharedLibraryAddress,
}

impl vector_usize_emplace_back_usize_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_usize::__Cr___emplace_back_assume_capacity_usize_ref_usize_ref_473_ad8ad((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_MemoryRegion::__emplace_back_assume_capacity_MemoryRegion((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_SharedLibraryAddress::__emplace_back_assume_capacity_i8_array_ref_usize_ref_usize_ref(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
            (*this).__args_2,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1092 {
    pub __end: *mut *mut MemoryRegion,
    pub __args: *mut MemoryRegion,
    pub this_: *mut vector_MemoryRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1092 {
    pub __end: *mut *mut OS_SharedLibraryAddress,
    pub __args_1: *const [i8; 128],
    pub __args_2: *mut usize,
    pub __args_3: *const usize,
    pub this_: *mut vector_SharedLibraryAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_usize_emplace_back_usize_ref_Lambda_1092 {
    pub __end: *mut *mut usize,
    pub __args: *const usize,
    pub this_: *mut vector_usize,
}

impl vector_usize_emplace_back_usize_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_usize::__Cr___emplace_back_slow_path_usize_ref_usize_ref_1053_36652((*this).this_, (*this).__args);
    }
}

impl vector_MemoryRegion_emplace_back_MemoryRegion_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_MemoryRegion::__emplace_back_slow_path_MemoryRegion((*this).this_, (*this).__args);
    }
}

impl vector_SharedLibraryAddress_emplace_back_i8_array_ref_usize_ref_usize_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_SharedLibraryAddress::__emplace_back_slow_path_i8_array_ref_usize_ref_usize_ref(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
            (*this).__args_3,
        );
    }
}
