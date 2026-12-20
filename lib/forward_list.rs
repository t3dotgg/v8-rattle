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

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::{
    AllocationGuardAstRawString, AllocationGuardHeapNumberRequest, AllocationGuardMessageDetails, __allocation_guard,
    __construct_at_ptr_4, __static_fancy_pointer_cast, allocator, allocator_traits, pointer_traits,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::codegen::assembler::HeapNumberRequest;
use crate::src::copies::lib::memory::__construct_at_ast_raw_string;
use crate::src::handles::handles::Handle;
use crate::src::objects::module::{InState, ModuleStatus};
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::parsing::pending_compilation_error_handler::MessageDetails;
use crate::src::zone::zone_allocator::ZoneAllocator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node<_NodePtr> {
    pub __next: _NodePtr,
}

pub type ForwardBeginNodeSourceTextModule = __forward_begin_node<
    *mut __forward_list_node<Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
>;

pub type ForwardBeginNodeSourceTextModule_2 =
    __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>>;

impl<T: Copy> __forward_begin_node<*mut __forward_list_node<T>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next: std::ptr::null_mut::<__forward_list_node<T>>() } }

    #[inline]
    pub unsafe fn with_n(__n: *mut __forward_list_node<T>) -> Self { Self { __next: __n } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node<_Tp> {
    pub base: __forward_begin_node<*mut __forward_list_node<_Tp>>,
    pub __value: _Tp,
}

impl<_Tp: Copy> __forward_list_node<_Tp> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut _Tp { &raw mut (*this).__value }

    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self { base: __forward_begin_node::<*mut __forward_list_node<_Tp>>::with_n(__next), __value: rt::room::<_Tp>() }
    }
}

impl __forward_list_node<*const AstRawString> {
    #[inline]
    pub unsafe fn from_ast_raw_string(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node::<*mut __forward_list_node<*const AstRawString>>::with_n(__next),
            __value: std::ptr::null::<AstRawString>(),
        }
    }
}

impl<_Tp: Copy> NewWithZone<*mut __forward_list_node<_Tp>, (), false, (), (), false> for __forward_list_node<_Tp> {
    #[inline(always)]
    unsafe fn new(__next: *mut Self) -> Self { __forward_list_node::<_Tp>::new(__next) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator<_NodePtr> {
    pub __ptr: *mut __forward_begin_node<_NodePtr>,
}

pub type ForwardListIteratorSourceTextModule = __forward_list_iterator<
    *mut __forward_list_node<Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
>;

pub type ForwardListIteratorSourceTextModule_2 = __forward_list_iterator<
    *mut __forward_list_node<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
>;

impl<T: Copy> __forward_list_iterator<*mut __forward_list_node<T>> {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr: std::ptr::null_mut::<__forward_begin_node<*mut __forward_list_node<T>>>() }
    }

    #[inline]
    pub unsafe fn from___forward_list_node(__p: *mut __forward_list_node<T>) -> Self {
        Self {
            __ptr: __static_fancy_pointer_cast::<
                __forward_list_node<T>,
                __forward_begin_node<*mut __forward_list_node<T>>,
            >(__p),
        }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut T {
        __forward_list_node::<T>::__get_value(__static_fancy_pointer_cast::<
            __forward_begin_node<*mut __forward_list_node<T>>,
            __forward_list_node<T>,
        >((*this).__ptr))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__ptr = __static_fancy_pointer_cast::<
            __forward_list_node<T>,
            __forward_begin_node<*mut __forward_list_node<T>>,
        >((*(*this).__ptr).__next);
        this
    }
}

#[inline]
pub unsafe fn eq<T: Copy>(
    __x: __forward_list_iterator<*mut __forward_list_node<T>>,
    __y: __forward_list_iterator<*mut __forward_list_node<T>>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne<T: Copy>(
    __x: __forward_list_iterator<*mut __forward_list_node<T>>,
    __y: __forward_list_iterator<*mut __forward_list_node<T>>,
) -> bool {
    !eq::<T>(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_const_iterator {
    pub __ptr: *mut __forward_begin_node<*mut __forward_list_node<MessageDetails>>,
}

impl __forward_list_const_iterator {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr: std::ptr::null_mut::<__forward_begin_node<*mut __forward_list_node<MessageDetails>>>() }
    }

    #[inline]
    pub unsafe fn from_message_details(__p: *mut __forward_list_node<MessageDetails>) -> Self {
        Self {
            __ptr: __static_fancy_pointer_cast::<
                __forward_list_node<MessageDetails>,
                __forward_begin_node<*mut __forward_list_node<MessageDetails>>,
            >(__p),
        }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const MessageDetails {
        __forward_list_node::<MessageDetails>::__get_value(__static_fancy_pointer_cast::<
            __forward_begin_node<*mut __forward_list_node<MessageDetails>>,
            __forward_list_node<MessageDetails>,
        >((*this).__ptr))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__ptr = __static_fancy_pointer_cast::<
            __forward_list_node<MessageDetails>,
            __forward_begin_node<*mut __forward_list_node<MessageDetails>>,
        >((*(*this).__ptr).__next);
        this
    }
}

#[inline]
pub unsafe fn eq_message_details(__x: __forward_list_const_iterator, __y: __forward_list_const_iterator) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne_message_details(__x: __forward_list_const_iterator, __y: __forward_list_const_iterator) -> bool {
    !eq_message_details(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_base<_Tp> {
    pub __before_begin: __forward_begin_node<*mut __forward_list_node<_Tp>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForwardListBaseSourceTextModule<_Tp> {
    pub __before_begin: __forward_begin_node<*mut __forward_list_node<_Tp>>,
    pub __alloc: ZoneAllocator<__forward_list_node<_Tp>>,
}

impl<_Tp: Copy> __forward_list_base<_Tp> {
    #[inline]
    pub unsafe fn __before_begin_mut(this: *mut Self) -> *mut __forward_begin_node<*mut __forward_list_node<_Tp>> {
        pointer_traits::<*mut __forward_begin_node<*mut __forward_list_node<_Tp>>>::pointer_to(
            &raw mut (*this).__before_begin,
        )
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { __before_begin: __forward_begin_node::<*mut __forward_list_node<_Tp>>::new() }
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __forward_list_node<_Tp>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__forward_list_node<_Tp>>>::deallocate::<__forward_list_node<_Tp>>(
            &raw mut (*this).__before_begin as *mut allocator<__forward_list_node<_Tp>>,
            __node,
            1,
        );
    }

    pub unsafe fn destroy(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*Self::__before_begin_mut(this)).__next;
        while !p.is_null() {
            let next = (*(p as *mut __forward_begin_node<*mut __forward_list_node<_Tp>>)).__next;
            Self::__delete_node(this, p);
            p = next;
        }
        (*Self::__before_begin_mut(this)).__next = std::ptr::null_mut::<__forward_list_node<_Tp>>();
    }
}

impl<const N: i32> ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn __before_begin_mut(
        this: *mut Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>> {
        pointer_traits::<*mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>>>::pointer_to(&raw mut (*this).__before_begin)
    }

    #[inline]
    pub unsafe fn __before_begin(
        this: *const Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>> {
        pointer_traits::<*mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>>>::pointer_to(&raw const (*this).__before_begin as *mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>>)
    }

    #[inline]
    pub unsafe fn new(__a: ZoneAllocator<Handle<InState<SourceTextModule, N>>>) -> Self {
        Self {
            __before_begin: __forward_begin_node::<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>>::new(
            ),
            __alloc: ZoneAllocator::<__forward_list_node<Handle<InState<SourceTextModule, N>>>>::from_other::<
                Handle<InState<SourceTextModule, N>>,
            >(__a),
        }
    }

    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __next: *mut __forward_list_node<Handle<InState<SourceTextModule, N>>>,
        __args: *const Handle<InState<SourceTextModule, N>>,
    ) -> *mut __forward_list_node<Handle<InState<SourceTextModule, N>>> {
        rt::local!(
            guard = __allocation_guard::<
                ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>,
                __forward_list_node<Handle<InState<SourceTextModule, N>>>,
            >::construct((*this).__alloc, 1)
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_4::<
            __forward_list_node<Handle<InState<SourceTextModule, N>>>,
            *mut __forward_list_node<Handle<InState<SourceTextModule, N>>>,
            (),
            false,
            (),
            (),
            false,
        >(
            __allocation_guard::<
                ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>,
                __forward_list_node<Handle<InState<SourceTextModule, N>>>,
            >::__get(guard),
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>>::construct_ref_3::<
            *mut ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>,
            Handle<InState<SourceTextModule, N>>,
        >(
            &raw mut (*this).__alloc,
            __forward_list_node::<Handle<InState<SourceTextModule, N>>>::__get_value(__allocation_guard::<
                ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>,
                __forward_list_node<Handle<InState<SourceTextModule, N>>>,
            >::__get(guard)),
            *__args,
        );
        __allocation_guard::<
            ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>,
            __forward_list_node<Handle<InState<SourceTextModule, N>>>,
        >::__release_ptr(guard)
    }

    pub unsafe fn destroy(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        (*Self::__before_begin_mut(this)).__next =
            std::ptr::null_mut::<__forward_list_node<Handle<InState<SourceTextModule, N>>>>();
    }
}

impl __forward_list_base<MessageDetails> {
    #[inline]
    pub unsafe fn __before_begin(
        this: *const Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<MessageDetails>> {
        pointer_traits::<*mut __forward_begin_node<*mut __forward_list_node<MessageDetails>>>::pointer_to(
            &raw const (*this).__before_begin as *mut __forward_begin_node<*mut __forward_list_node<MessageDetails>>,
        )
    }

    #[inline]
    pub unsafe fn __create_node_message_details(
        this: *mut Self,
        __next: *mut __forward_list_node<MessageDetails>,
        __args: *mut MessageDetails,
    ) -> *mut __forward_list_node<MessageDetails> {
        rt::object!(
            guard = AllocationGuardMessageDetails::construct_allocator(
                allocator::<__forward_list_node<MessageDetails>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_4::<
            __forward_list_node<MessageDetails>,
            *mut __forward_list_node<MessageDetails>,
            (),
            false,
            (),
            (),
            false,
        >(AllocationGuardMessageDetails::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__forward_list_node<MessageDetails>>>::construct_ref_4::<
            allocator<__forward_list_node<MessageDetails>>,
            MessageDetails,
        >(
            allocator::<__forward_list_node<MessageDetails>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<MessageDetails>::__get_value(AllocationGuardMessageDetails::__get(guard)),
            __args,
        );
        AllocationGuardMessageDetails::__release_ptr(guard)
    }
}

impl __forward_list_base<*const AstRawString> {
    #[inline]
    pub unsafe fn __create_node_ast_raw_string_ref(
        this: *mut Self,
        __next: *mut __forward_list_node<*const AstRawString>,
        __args: *mut *const AstRawString,
    ) -> *mut __forward_list_node<*const AstRawString> {
        rt::object!(
            guard = AllocationGuardAstRawString::construct_allocator(
                allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ast_raw_string(AllocationGuardAstRawString::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__forward_list_node<*const AstRawString>>>::construct_ref_3::<
            allocator<__forward_list_node<*const AstRawString>>,
            *const AstRawString,
        >(
            allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<*const AstRawString>::__get_value(AllocationGuardAstRawString::__get(guard)),
            *__args,
        );
        AllocationGuardAstRawString::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_ast_raw_string(
        this: *mut Self,
        __next: *mut __forward_list_node<*const AstRawString>,
        __args: *const *const AstRawString,
    ) -> *mut __forward_list_node<*const AstRawString> {
        rt::object!(
            guard = AllocationGuardAstRawString::construct_allocator(
                allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ast_raw_string(AllocationGuardAstRawString::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__forward_list_node<*const AstRawString>>>::construct_ref_3::<
            allocator<__forward_list_node<*const AstRawString>>,
            *const AstRawString,
        >(
            allocator::<__forward_list_node<*const AstRawString>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<*const AstRawString>::__get_value(AllocationGuardAstRawString::__get(guard)),
            *__args,
        );
        AllocationGuardAstRawString::__release_ptr(guard)
    }
}

impl __forward_list_base<HeapNumberRequest> {
    #[inline]
    pub unsafe fn __create_node_heap_number_request(
        this: *mut Self,
        __next: *mut __forward_list_node<HeapNumberRequest>,
        __args: *const HeapNumberRequest,
    ) -> *mut __forward_list_node<HeapNumberRequest> {
        rt::object!(
            guard = AllocationGuardHeapNumberRequest::construct_allocator(
                allocator::<__forward_list_node<HeapNumberRequest>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_4::<
            __forward_list_node<HeapNumberRequest>,
            *mut __forward_list_node<HeapNumberRequest>,
            (),
            false,
            (),
            (),
            false,
        >(AllocationGuardHeapNumberRequest::__get(guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__forward_list_node<HeapNumberRequest>>>::construct_ref_3::<
            allocator<__forward_list_node<HeapNumberRequest>>,
            HeapNumberRequest,
        >(
            allocator::<__forward_list_node<HeapNumberRequest>> { _empty: 0, _of: std::marker::PhantomData },
            __forward_list_node::<HeapNumberRequest>::__get_value(AllocationGuardHeapNumberRequest::__get(guard)),
            *__args,
        );
        AllocationGuardHeapNumberRequest::__release_ptr(guard)
    }
}

impl<_Tp: Copy> BeforeBegin<_Tp> for __forward_list_base<_Tp> {
    #[inline(always)]
    unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node<*mut __forward_list_node<_Tp>> {
        __forward_list_base::<_Tp>::__before_begin_mut(this)
    }
}

impl<const N: i32> BeforeBegin<Handle<InState<SourceTextModule, N>>>
    for ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>
{
    #[inline(always)]
    unsafe fn __before_begin(
        this: *mut Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>> {
        ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::__before_begin_mut(this)
    }
}

impl<const N: i32> BeforeBegin_2<Handle<InState<SourceTextModule, N>>>
    for ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>
{
    #[inline(always)]
    unsafe fn __before_begin(
        this: *const Self,
    ) -> *mut __forward_begin_node<*mut __forward_list_node<Handle<InState<SourceTextModule, N>>>> {
        ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::__before_begin(this)
    }
}

rt::forward!(__forward_list_base<MessageDetails> as BeforeBegin_2<MessageDetails>: __before_begin(this: *const Self) -> *mut __forward_begin_node<*mut __forward_list_node<MessageDetails>> = __forward_list_base::<MessageDetails>::__before_begin);
rt::forward!(__forward_list_base<*const AstRawString> as CreateNode<*const AstRawString, *mut *const AstRawString, *mut *const AstRawString>: __create_node(this: *mut Self, __next: *mut __forward_list_node<*const AstRawString>, __args: *mut *const AstRawString) -> *mut __forward_list_node<*const AstRawString> = __forward_list_base::<*const AstRawString>::__create_node_ast_raw_string_ref);
rt::forward!(__forward_list_base<*const AstRawString> as CreateNode<*const AstRawString, *const *const AstRawString, *const *const AstRawString>: __create_node(this: *mut Self, __next: *mut __forward_list_node<*const AstRawString>, __args: *const *const AstRawString) -> *mut __forward_list_node<*const AstRawString> = __forward_list_base::<*const AstRawString>::__create_node_ast_raw_string);

impl<const N: i32>
    CreateNodeSourceTextModule<Handle<InState<SourceTextModule, N>>, *const Handle<InState<SourceTextModule, N>>>
    for ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __next: *mut __forward_list_node<Handle<InState<SourceTextModule, N>>>,
        __args: *const Handle<InState<SourceTextModule, N>>,
    ) -> *mut __forward_list_node<Handle<InState<SourceTextModule, N>>> {
        ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::__create_node(this, __next, __args)
    }
}

rt::forward!(__forward_list_base<HeapNumberRequest> as CreateNodeSourceTextModule<HeapNumberRequest, *const HeapNumberRequest>: __create_node(this: *mut Self, __next: *mut __forward_list_node<HeapNumberRequest>, __args: *const HeapNumberRequest) -> *mut __forward_list_node<HeapNumberRequest> = __forward_list_base::<HeapNumberRequest>::__create_node_heap_number_request);
rt::forward!(__forward_list_base<MessageDetails> as CreateNode<MessageDetails, *mut MessageDetails, MessageDetails>: __create_node(this: *mut Self, __next: *mut __forward_list_node<MessageDetails>, __args: *mut MessageDetails) -> *mut __forward_list_node<MessageDetails> = __forward_list_base::<MessageDetails>::__create_node_message_details);

impl<_Tp: Copy> Destroy for __forward_list_base<_Tp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __forward_list_base::<_Tp>::destroy(this) }
}

impl<const N: i32> Destroy for ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::destroy(this)
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list<_Tp, _Alloc = allocator<_Tp>, T = __forward_list_base<_Tp>> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

pub type ForwardListAstRawString =
    forward_list<*const AstRawString, allocator<*const AstRawString>, __forward_list_base<*const AstRawString>>;

impl<_Tp: Copy, _Alloc: Copy, T: Copy> forward_list<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(this as *mut T);
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __forward_list_iterator<*mut __forward_list_node<_Tp>>
    where
        T: BeforeBegin<_Tp>,
    {
        __forward_list_iterator::<*mut __forward_list_node<_Tp>>::from___forward_list_node(
            (*<T as BeforeBegin<_Tp>>::__before_begin(this as *mut T)).__next,
        )
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __forward_list_iterator<*mut __forward_list_node<_Tp>> {
        __forward_list_iterator::<*mut __forward_list_node<_Tp>>::new(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool
    where
        T: BeforeBegin_2<_Tp>,
    {
        (*<T as BeforeBegin_2<_Tp>>::__before_begin(this as *const T)).__next.is_null()
    }

    pub unsafe fn push_front(this: *mut Self, __v: *const _Tp)
    where
        T: BeforeBegin<_Tp> + CreateNodeSourceTextModule<_Tp, *const _Tp>,
    {
        (*<T as BeforeBegin<_Tp>>::__before_begin(this as *mut T)).__next =
            <T as CreateNodeSourceTextModule<_Tp, *const _Tp>>::__create_node(
                this as *mut T,
                /* next = */ (*<T as BeforeBegin<_Tp>>::__before_begin(this as *mut T)).__next,
                __v,
            );
    }
}

pub type ForwardListSourceTextModuleEvaluating = forward_list<
    Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ZoneAllocator<Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
    ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
>;

pub type ForwardListSourceTextModuleLinking = forward_list<
    Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ZoneAllocator<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
    ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
>;

impl<_Tp: Copy> forward_list<_Tp, allocator<_Tp>, __forward_list_base<_Tp>> {
    /// = default;
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __forward_list_base::<_Tp>::new(), _of: std::marker::PhantomData } }

    pub unsafe fn emplace_front<T: Copy, _Args0: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __forward_list_base<_Tp>: CreateNode<_Tp, T, _Args0>,
    {
        (*__forward_list_base::<_Tp>::__before_begin_mut(this as *mut __forward_list_base<_Tp>)).__next =
            <__forward_list_base<_Tp> as CreateNode<_Tp, T, _Args0>>::__create_node(
                this as *mut __forward_list_base<_Tp>,
                /* next = */
                (*__forward_list_base::<_Tp>::__before_begin_mut(this as *mut __forward_list_base<_Tp>)).__next,
                __args,
            );
        __forward_list_node::<_Tp>::__get_value(
            (*__forward_list_base::<_Tp>::__before_begin_mut(this as *mut __forward_list_base<_Tp>)).__next,
        )
    }
}

impl forward_list<MessageDetails> {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __forward_list_const_iterator {
        __forward_list_const_iterator::from_message_details(
            (*__forward_list_base::<MessageDetails>::__before_begin(
                this as *const __forward_list_base<MessageDetails>,
            ))
            .__next,
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __forward_list_const_iterator {
        __forward_list_const_iterator::new(std::ptr::null_mut::<rt::c_void>())
    }
}

impl<const N: i32>
    forward_list<
        Handle<InState<SourceTextModule, N>>,
        ZoneAllocator<Handle<InState<SourceTextModule, N>>>,
        ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>,
    >
{
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut Handle<InState<SourceTextModule, N>> {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"forward_list:776: libc++ Hardening assertion !empty() failed: forward_list::front called on an empty list\n".as_ptr()));
        __forward_list_node::<Handle<InState<SourceTextModule, N>>>::__get_value(
            (*ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::__before_begin_mut(
                this as *mut ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>,
            ))
            .__next,
        )
    }

    #[inline]
    pub unsafe fn with_a(__a: ZoneAllocator<Handle<InState<SourceTextModule, N>>>) -> Self {
        Self {
            base: ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::new(__a),
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"forward_list:1126: libc++ Hardening assertion !empty() failed: forward_list::pop_front called on an empty list\n".as_ptr()));
        let p = (*ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::__before_begin_mut(
            this as *mut ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>,
        ))
        .__next;
        (*ForwardListBaseSourceTextModule::<Handle<InState<SourceTextModule, N>>>::__before_begin_mut(
            this as *mut ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>,
        ))
        .__next = (*p).base.__next;
    }
}

impl rt::Destroy for ForwardListAstRawString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForwardListAstRawString) { ForwardListAstRawString::destroy(this) }
}

pub trait BeforeBegin<_Tp>: Sized {
    unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node<*mut __forward_list_node<_Tp>>;
}

pub trait BeforeBegin_2<_Tp>: Sized {
    unsafe fn __before_begin(this: *const Self) -> *mut __forward_begin_node<*mut __forward_list_node<_Tp>>;
}

pub trait CreateNode<_Tp, T, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __next: *mut __forward_list_node<_Tp>,
        __args: T,
    ) -> *mut __forward_list_node<_Tp>;
}

pub trait CreateNodeSourceTextModule<_Tp, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __next: *mut __forward_list_node<_Tp>,
        __args: _Args0,
    ) -> *mut __forward_list_node<_Tp>;
}
