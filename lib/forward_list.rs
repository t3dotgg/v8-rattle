// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/forward_list

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocation_guard::{
    __allocation_guard, __allocation_guard_5c76, __allocation_guard_8ee9, __allocation_guard_b837,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_8b37, allocator_traits_cb1f, allocator_traits_fe1d,
};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_e27ef;
use crate::lib::__memory::pointer_traits::{
    __Cr___static_fancy_pointer_cast_T_245_164bf, pointer_traits, pointer_traits_3c31,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::codegen::assembler::HeapNumberRequest;
use crate::src::copies::lib::__memory::construct_at::__construct_at_21b9;
use crate::src::handles::handles::{Handle, Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_4};
use crate::src::objects::module::internal_Module_InState_25c13;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler_MessageDetails;
use crate::src::zone::zone_allocator::ZoneAllocator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node<_NodePtr> {
    pub __next_: _NodePtr,
}

impl<T: Copy> __forward_begin_node<*mut __forward_list_node<T>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<__forward_list_node<T>>() } }

    #[inline]
    pub unsafe fn new_T(__n: *mut __forward_list_node<T>) -> Self { Self { __next_: __n } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node<_Tp> {
    pub base: __forward_begin_node<*mut __forward_list_node<_Tp>>,
    pub __value_: _Tp,
}

impl<_Tp: Copy> __forward_list_node<_Tp> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut _Tp { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self { base: __forward_begin_node::<*mut __forward_list_node<_Tp>>::new_T(__next), __value_: rt::room::<_Tp>() }
    }
}

impl __forward_list_node<*const AstRawString> {
    #[inline]
    pub unsafe fn new___forward_list_node_const_AstRawString_ptr_void_ptr_ptr(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node::<*mut __forward_list_node<*const AstRawString>>::new_T(__next),
            __value_: std::ptr::null::<AstRawString>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator<_NodePtr> {
    pub __ptr_: *mut __forward_begin_node<_NodePtr>,
}

impl<T: Copy> __forward_list_iterator<*mut __forward_list_node<T>> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node<*mut __forward_list_node<T>>>() }
    }

    #[inline]
    pub unsafe fn new(__p: *mut __forward_list_node<T>) -> Self {
        Self {
            __ptr_: __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __forward_list_node<T>,
                __forward_begin_node<*mut __forward_list_node<T>>,
            >(__p),
        }
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut T {
        __forward_list_node::<T>::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __forward_begin_node<*mut __forward_list_node<T>>,
            __forward_list_node<T>,
        >((*this).__ptr_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __forward_list_node<T>,
            __forward_begin_node<*mut __forward_list_node<T>>,
        >((*(*this).__ptr_).__next_);
        this
    }
}

#[inline]
pub unsafe fn op_eq<T: Copy>(
    __x: __forward_list_iterator<*mut __forward_list_node<T>>,
    __y: __forward_list_iterator<*mut __forward_list_node<T>>,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne<T: Copy>(
    __x: __forward_list_iterator<*mut __forward_list_node<T>>,
    __y: __forward_list_iterator<*mut __forward_list_node<T>>,
) -> bool {
    !op_eq::<T>(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_const_iterator_be2f {
    pub __ptr_: *mut __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
}

impl __forward_list_const_iterator_be2f {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
            >(),
        }
    }

    #[inline]
    pub unsafe fn new___forward_list_node_MessageDetails_void_ptr_ptr(
        __p: *mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
    ) -> Self {
        Self {
            __ptr_: __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
                __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
            >(__p),
        }
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const PendingCompilationErrorHandler_MessageDetails {
        __forward_list_node::<PendingCompilationErrorHandler_MessageDetails>::__get_value(
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
                __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
            >((*this).__ptr_),
        )
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
            __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
        >((*(*this).__ptr_).__next_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___forward_list_const_iterator_be2f_ref(
    __x: __forward_list_const_iterator_be2f,
    __y: __forward_list_const_iterator_be2f,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___forward_list_const_iterator_be2f_ref(
    __x: __forward_list_const_iterator_be2f,
    __y: __forward_list_const_iterator_be2f,
) -> bool {
    !op_eq___forward_list_const_iterator_be2f_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___forward_list_base_cba2b<_Tp> {
    pub __before_begin_: __forward_begin_node<*mut __forward_list_node<_Tp>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___forward_list_base_a0fe7<_Tp> {
    pub __before_begin_: __forward_begin_node<*mut __forward_list_node<_Tp>>,
    pub __alloc_: ZoneAllocator<__forward_list_node<_Tp>>,
}

impl<_Tp: Copy> __Cr___forward_list_base_cba2b<_Tp> {
    #[inline]
    pub unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node<*mut __forward_list_node<_Tp>> {
        pointer_traits::<*mut __forward_begin_node<*mut __forward_list_node<_Tp>>>::pointer_to(
            &raw mut (*this).__before_begin_,
        )
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { __before_begin_: __forward_begin_node::<*mut __forward_list_node<_Tp>>::new() }
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __forward_list_node<_Tp>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__forward_list_node<_Tp>>>::__Cr_deallocate_T_T_usize_3a201(
            this as *mut allocator<__forward_list_node<_Tp>>,
            __node,
            1,
        );
    }

    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*Self::__before_begin(this)).__next_;
        while !p.is_null() {
            let next = (*p).base.__next_;
            Self::__delete_node(this, p);
            p = next;
        }
        (*Self::__before_begin(this)).__next_ = std::ptr::null_mut::<__forward_list_node<_Tp>>();
    }
}

impl<const N: i32> __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn __before_begin(
        this: *mut Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>
    {
        pointer_traits::<
            *mut __forward_begin_node<
                *mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >,
        >::pointer_to(&raw mut (*this).__before_begin_)
    }

    #[inline]
    pub unsafe fn __before_begin_const(
        this: *const Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>
    {
        pointer_traits::<
            *mut __forward_begin_node<
                *mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >,
        >::pointer_to(
            &raw const (*this).__before_begin_
                as *mut __forward_begin_node<
                    *mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
                >,
        )
    }

    #[inline]
    pub unsafe fn new(__a: ZoneAllocator<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>) -> Self {
        Self {
            __before_begin_: __forward_begin_node::<
                *mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >::new(),
            __alloc_:
                ZoneAllocator::<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>::new_T::<
                    Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
                >(__a),
        }
    }

    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __next: *mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
        __args: *const Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
    ) -> *mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>> {
        rt::local!(
            guard,
            __allocation_guard<
                ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
                __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >
        );
        __allocation_guard::<
            ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
            __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
        >::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_43_e27ef::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>(
            __allocation_guard::<
                ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
                __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >::__get(guard),
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<
            ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
        >::__Cr_construct_T_T_T_361_17111::<
            *mut ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
            Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
        >(
            &raw mut (*this).__alloc_,
            __forward_list_node::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__get_value(
                __allocation_guard::<
                    ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
                    __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
                >::__get(guard),
            ),
            *__args,
        );
        __allocation_guard::<
            ZoneAllocator<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>,
            __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
        >::__release_ptr(guard)
    }

    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        (*Self::__before_begin(this)).__next_ =
            std::ptr::null_mut::<__forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>();
    }
}

impl __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails> {
    #[inline]
    pub unsafe fn __before_begin_const(
        this: *const Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>> {
        pointer_traits_3c31::pointer_to(
            &raw const (*this).__before_begin_
                as *mut __forward_begin_node<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
        )
    }

    #[inline]
    pub unsafe fn __create_node_MessageDetails(
        this: *mut Self,
        __next: *mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
        __args: *mut PendingCompilationErrorHandler_MessageDetails,
    ) -> *mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails> {
        rt::local!(guard, __allocation_guard_b837);
        __allocation_guard_b837::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__forward_list_node<PendingCompilationErrorHandler_MessageDetails>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_43_e27ef::<PendingCompilationErrorHandler_MessageDetails>(
            __allocation_guard_b837::__get(guard),
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_fe1d::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<__forward_list_node<PendingCompilationErrorHandler_MessageDetails>>,
            PendingCompilationErrorHandler_MessageDetails,
        >(
            allocator::<__forward_list_node<PendingCompilationErrorHandler_MessageDetails>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            __forward_list_node::<PendingCompilationErrorHandler_MessageDetails>::__get_value(
                __allocation_guard_b837::__get(guard),
            ),
            __args,
        );
        __allocation_guard_b837::__release_ptr(guard)
    }
}

impl __Cr___forward_list_base_cba2b<*const AstRawString> {
    #[inline]
    pub unsafe fn __Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_a2ac0(
        this: *mut Self,
        __next: *mut __forward_list_node<*const AstRawString>,
        __args: *mut *const AstRawString,
    ) -> *mut __forward_list_node<*const AstRawString> {
        rt::local!(guard, __allocation_guard_5c76);
        __allocation_guard_5c76::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_21b9(__allocation_guard_5c76::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_cb1f::__Cr_construct_T_T_T_361_17111::<
            allocator<__forward_list_node<*const AstRawString>>,
            *const AstRawString,
        >(
            allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<*const AstRawString>::__get_value(__allocation_guard_5c76::__get(guard)),
            *__args,
        );
        __allocation_guard_5c76::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_3f82f(
        this: *mut Self,
        __next: *mut __forward_list_node<*const AstRawString>,
        __args: *const *const AstRawString,
    ) -> *mut __forward_list_node<*const AstRawString> {
        rt::local!(guard, __allocation_guard_5c76);
        __allocation_guard_5c76::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_21b9(__allocation_guard_5c76::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_cb1f::__Cr_construct_T_T_T_361_17111::<
            allocator<__forward_list_node<*const AstRawString>>,
            *const AstRawString,
        >(
            allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<*const AstRawString>::__get_value(__allocation_guard_5c76::__get(guard)),
            *__args,
        );
        __allocation_guard_5c76::__release_ptr(guard)
    }
}

impl __Cr___forward_list_base_cba2b<HeapNumberRequest> {
    #[inline]
    pub unsafe fn __create_node_HeapNumberRequest_ref(
        this: *mut Self,
        __next: *mut __forward_list_node<HeapNumberRequest>,
        __args: *const HeapNumberRequest,
    ) -> *mut __forward_list_node<HeapNumberRequest> {
        rt::local!(guard, __allocation_guard_8ee9);
        __allocation_guard_8ee9::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__forward_list_node<HeapNumberRequest>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_43_e27ef::<HeapNumberRequest>(__allocation_guard_8ee9::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8b37::__Cr_construct_T_T_T_361_17111::<
            allocator<__forward_list_node<HeapNumberRequest>>,
            HeapNumberRequest,
        >(
            allocator::<__forward_list_node<HeapNumberRequest>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<HeapNumberRequest>::__get_value(__allocation_guard_8ee9::__get(guard)),
            *__args,
        );
        __allocation_guard_8ee9::__release_ptr(guard)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list<_Tp, _Alloc, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

pub type forward_list_const_AstRawString_ptr = forward_list<
    *const AstRawString,
    allocator<*const AstRawString>,
    __Cr___forward_list_base_cba2b<*const AstRawString>,
>;

impl rt::Destroy for forward_list_const_AstRawString_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut forward_list_const_AstRawString_ptr) {
        forward_list_const_AstRawString_ptr::__Cr_dtor_10cd7(this)
    }
}

impl<_Tp: Copy> forward_list<_Tp, allocator<_Tp>, __Cr___forward_list_base_cba2b<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_10cd7(this: *mut Self) {
        __Cr___forward_list_base_cba2b::<_Tp>::dtor(this as *mut __Cr___forward_list_base_cba2b<_Tp>);
    }

    /// = default;
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: __Cr___forward_list_base_cba2b::<_Tp>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_begin_88b69(this: *mut Self) -> __forward_list_iterator<*mut __forward_list_node<_Tp>> {
        __forward_list_iterator::<*mut __forward_list_node<_Tp>>::new(
            (*__Cr___forward_list_base_cba2b::<_Tp>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<_Tp>))
                .__next_,
        )
    }
}

pub type forward_list_3a85 = forward_list<
    Handle_InState_SourceTextModule_4,
    ZoneAllocator<Handle_InState_SourceTextModule_4>,
    __Cr___forward_list_base_a0fe7<Handle_InState_SourceTextModule_4>,
>;

impl<const N: i32>
    forward_list<
        Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
        ZoneAllocator<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
        __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_6b09f(this: *mut Self) {
        __Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::dtor(
            this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_begin_003cd(
        this: *mut Self,
    ) -> __forward_list_iterator<*mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>
    {
        __forward_list_iterator::<*mut __forward_list_node<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>>::new((*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_)
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_e8f93(this: *const Self) -> bool {
        (*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin_const(this as *const __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_.is_null()
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut Handle<internal_Module_InState_25c13<SourceTextModule, N>> {
        rt::check!(!Self::__Cr_empty_const_e8f93(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"forward_list:776: libc++ Hardening assertion !empty() failed: forward_list::front called on an empty list\n".as_ptr()));
        __forward_list_node::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__get_value((*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_)
    }

    #[inline]
    pub unsafe fn new_T(__a: ZoneAllocator<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>) -> Self {
        Self {
            base: __Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::new(
                __a,
            ),
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn push_front(this: *mut Self, __v: *const Handle<internal_Module_InState_25c13<SourceTextModule, N>>) {
        (*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_ = __Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__create_node(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>, /* next = */ (*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_, __v);
    }

    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(!Self::__Cr_empty_const_e8f93(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"forward_list:1126: libc++ Hardening assertion !empty() failed: forward_list::pop_front called on an empty list\n".as_ptr()));
        let p = (*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_;
        (*__Cr___forward_list_base_a0fe7::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::__before_begin(this as *mut __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>)).__next_ = (*p).base.__next_;
    }
}

pub type forward_list_7333 = forward_list<
    Handle_InState_SourceTextModule_2,
    ZoneAllocator<Handle_InState_SourceTextModule_2>,
    __Cr___forward_list_base_a0fe7<Handle_InState_SourceTextModule_2>,
>;

pub type forward_list_HeapNumberRequest =
    forward_list<HeapNumberRequest, allocator<HeapNumberRequest>, __Cr___forward_list_base_cba2b<HeapNumberRequest>>;

pub type forward_list_MessageDetails = forward_list<
    PendingCompilationErrorHandler_MessageDetails,
    allocator<PendingCompilationErrorHandler_MessageDetails>,
    __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>,
>;

impl forward_list_MessageDetails {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __forward_list_const_iterator_be2f {
        __forward_list_const_iterator_be2f::new___forward_list_node_MessageDetails_void_ptr_ptr(
            (*__Cr___forward_list_base_cba2b::<PendingCompilationErrorHandler_MessageDetails>::__before_begin_const(
                this as *const __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>,
            ))
            .__next_,
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __forward_list_const_iterator_be2f {
        __forward_list_const_iterator_be2f::new(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_de1f1(this: *const Self) -> bool {
        (*__Cr___forward_list_base_cba2b::<PendingCompilationErrorHandler_MessageDetails>::__before_begin_const(
            this as *const __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>,
        ))
        .__next_
        .is_null()
    }

    pub unsafe fn emplace_front_MessageDetails(
        this: *mut Self,
        __args: *mut PendingCompilationErrorHandler_MessageDetails,
    ) -> *mut PendingCompilationErrorHandler_MessageDetails {
        (*__Cr___forward_list_base_cba2b::<PendingCompilationErrorHandler_MessageDetails>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>)).__next_ = __Cr___forward_list_base_cba2b::<PendingCompilationErrorHandler_MessageDetails>::__create_node_MessageDetails(this as *mut __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>, /* next = */ (*__Cr___forward_list_base_cba2b::<PendingCompilationErrorHandler_MessageDetails>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>)).__next_, __args);
        __forward_list_node::<PendingCompilationErrorHandler_MessageDetails>::__get_value(
            (*__Cr___forward_list_base_cba2b::<PendingCompilationErrorHandler_MessageDetails>::__before_begin(
                this as *mut __Cr___forward_list_base_cba2b<PendingCompilationErrorHandler_MessageDetails>,
            ))
            .__next_,
        )
    }
}

impl<_Tp: Copy, _Alloc: Copy, T: Copy> forward_list<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __forward_list_iterator<*mut __forward_list_node<_Tp>> {
        __forward_list_iterator::<*mut __forward_list_node<_Tp>>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl forward_list_const_AstRawString_ptr {
    pub unsafe fn __Cr_emplace_front_AstRawString_ptr_ref_AstRawString_ptr_ref_1103_fe274(
        this: *mut Self,
        __args: *mut *const AstRawString,
    ) -> *mut *const AstRawString {
        (*__Cr___forward_list_base_cba2b::<*const AstRawString>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>)).__next_ = __Cr___forward_list_base_cba2b::<*const AstRawString>::__Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_a2ac0(this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>, /* next = */ (*__Cr___forward_list_base_cba2b::<*const AstRawString>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>)).__next_, __args);
        __forward_list_node::<*const AstRawString>::__get_value(
            (*__Cr___forward_list_base_cba2b::<*const AstRawString>::__before_begin(
                this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>,
            ))
            .__next_,
        )
    }

    pub unsafe fn __Cr_emplace_front_AstRawString_ptr_ref_AstRawString_ptr_ref_1103_50df6(
        this: *mut Self,
        __args: *const *const AstRawString,
    ) -> *mut *const AstRawString {
        (*__Cr___forward_list_base_cba2b::<*const AstRawString>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>)).__next_ = __Cr___forward_list_base_cba2b::<*const AstRawString>::__Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_3f82f(this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>, /* next = */ (*__Cr___forward_list_base_cba2b::<*const AstRawString>::__before_begin(this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>)).__next_, __args);
        __forward_list_node::<*const AstRawString>::__get_value(
            (*__Cr___forward_list_base_cba2b::<*const AstRawString>::__before_begin(
                this as *mut __Cr___forward_list_base_cba2b<*const AstRawString>,
            ))
            .__next_,
        )
    }
}

impl forward_list_HeapNumberRequest {
    pub unsafe fn push_front_HeapNumberRequest_ref(this: *mut Self, __v: *const HeapNumberRequest) {
        (*__Cr___forward_list_base_cba2b::<HeapNumberRequest>::__before_begin(
            this as *mut __Cr___forward_list_base_cba2b<HeapNumberRequest>,
        ))
        .__next_ = __Cr___forward_list_base_cba2b::<HeapNumberRequest>::__create_node_HeapNumberRequest_ref(
            this as *mut __Cr___forward_list_base_cba2b<HeapNumberRequest>,
            /* next = */
            (*__Cr___forward_list_base_cba2b::<HeapNumberRequest>::__before_begin(
                this as *mut __Cr___forward_list_base_cba2b<HeapNumberRequest>,
            ))
            .__next_,
            __v,
        );
    }
}
