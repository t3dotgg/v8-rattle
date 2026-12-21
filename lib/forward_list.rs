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

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::{
    AllocationGuardMessageDetails, ConstructAtChunkSourceChunk, __allocation_guard, __construct_at_with_arg_2,
    __static_fancy_pointer_cast, allocator, allocator_traits, pointer_traits,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::codegen::assembler::HeapNumberRequest;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::module::{InState, ModuleStatus};
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::parsing::pending_compilation_error_handler::MessageDetails;
use crate::src::zone::zone_allocator::ZoneAllocator;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node<_NodePtr> {
    pub __next: _NodePtr,
}

pub type ForwardBeginNodeSourceTextModule = __forward_begin_node<
    Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>>,
>;

pub type ForwardBeginNodeSourceTextModule_2 = __forward_begin_node<
    Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>>,
>;

impl<T: Copy> __forward_begin_node<Ptr<__forward_list_node<T>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next: Ptr::null() } }

    #[inline]
    pub unsafe fn with_n(__n: Ptr<__forward_list_node<T>>) -> Self { Self { __next: __n } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node<_Tp> {
    pub base: __forward_begin_node<Ptr<__forward_list_node<_Tp>>>,
    pub __value: _Tp,
}

rt::derives!([_Tp: Copy] __forward_list_node<_Tp>, base: __forward_begin_node<Ptr<__forward_list_node<_Tp>>>);

impl<_Tp: Copy> __forward_list_node<_Tp> {
    #[inline]
    pub unsafe fn __get_value(&self) -> Ptr<_Tp> { self.__value.p() }

    #[inline]
    pub unsafe fn new(__next: Ptr<Self>) -> Self {
        Self { base: __forward_begin_node::with_n(__next), __value: rt::room::<_Tp>() }
    }
}

impl __forward_list_node<Ptr<AstRawString>> {
    #[inline]
    pub unsafe fn from_ast_raw_string(__next: Ptr<Self>) -> Self {
        Self { base: __forward_begin_node::with_n(__next), __value: Ptr::null() }
    }
}

rt::forward!(__forward_list_node<Ptr<AstRawString>> as NewWithZone<Ptr<__forward_list_node<Ptr<AstRawString>>>, false, (), (), (), false>: new(__next: Ptr<__forward_list_node<Ptr<AstRawString>>>) -> Self = Self::from_ast_raw_string);

impl<const N: i32>
    NewWithZone<Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>, false, (), (), (), false>
    for __forward_list_node<Handle_2<InState<SourceTextModule, N>>>
{
    #[inline(always)]
    unsafe fn new(__next: Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>) -> Self {
        __forward_list_node::<Handle_2<InState<SourceTextModule, N>>>::new(__next)
    }
}

rt::forward!(__forward_list_node<HeapNumberRequest> as NewWithZone<Ptr<__forward_list_node<HeapNumberRequest>>, false, (), (), (), false>: new(__next: Ptr<__forward_list_node<HeapNumberRequest>>) -> Self = Self::new);
rt::forward!(__forward_list_node<MessageDetails> as NewWithZone<Ptr<__forward_list_node<MessageDetails>>, false, (), (), (), false>: new(__next: Ptr<__forward_list_node<MessageDetails>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator<_NodePtr> {
    pub __ptr: Ptr<__forward_begin_node<_NodePtr>>,
}

pub type ForwardListIteratorSourceTextModule = __forward_list_iterator<
    Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>>,
>;

pub type ForwardListIteratorSourceTextModule_2 = __forward_list_iterator<
    Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>>,
>;

impl<T: Copy> __forward_list_iterator<Ptr<__forward_list_node<T>>> {
    #[inline]
    pub unsafe fn new(p1: Ptr<rt::c_void>) -> Self { Self { __ptr: Ptr::null() } }

    #[inline]
    pub unsafe fn from___forward_list_node(__p: Ptr<__forward_list_node<T>>) -> Self {
        Self { __ptr: __static_fancy_pointer_cast::<_, __forward_begin_node<Ptr<__forward_list_node<T>>>>(__p) }
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<T> {
        __static_fancy_pointer_cast::<_, __forward_list_node<T>>(self.__ptr).__get_value()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__ptr =
            __static_fancy_pointer_cast::<_, __forward_begin_node<Ptr<__forward_list_node<T>>>>(self.__ptr.__next);
        self.p()
    }
}

#[inline]
pub unsafe fn eq<T: Copy>(
    __x: __forward_list_iterator<Ptr<__forward_list_node<T>>>,
    __y: __forward_list_iterator<Ptr<__forward_list_node<T>>>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne<T: Copy>(
    __x: __forward_list_iterator<Ptr<__forward_list_node<T>>>,
    __y: __forward_list_iterator<Ptr<__forward_list_node<T>>>,
) -> bool {
    !eq(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_const_iterator {
    pub __ptr: Ptr<__forward_begin_node<Ptr<__forward_list_node<MessageDetails>>>>,
}

impl __forward_list_const_iterator {
    #[inline]
    pub unsafe fn new(p1: Ptr<rt::c_void>) -> Self { Self { __ptr: Ptr::null() } }

    #[inline]
    pub unsafe fn from_message_details(__p: Ptr<__forward_list_node<MessageDetails>>) -> Self {
        Self {
            __ptr: __static_fancy_pointer_cast::<_, __forward_begin_node<Ptr<__forward_list_node<MessageDetails>>>>(
                __p,
            ),
        }
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<MessageDetails> {
        __static_fancy_pointer_cast::<_, __forward_list_node<MessageDetails>>(self.__ptr).__get_value()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__ptr = __static_fancy_pointer_cast::<_, __forward_begin_node<Ptr<__forward_list_node<MessageDetails>>>>(
            self.__ptr.__next,
        );
        self.p()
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
    pub __before_begin: __forward_begin_node<Ptr<__forward_list_node<_Tp>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForwardListBaseSourceTextModule<_Tp> {
    pub __before_begin: __forward_begin_node<Ptr<__forward_list_node<_Tp>>>,
    pub __alloc: ZoneAllocator<__forward_list_node<_Tp>>,
}

impl<_Tp: Copy> __forward_list_base<_Tp> {
    #[inline]
    pub unsafe fn __before_begin_mut(&self) -> Ptr<__forward_begin_node<Ptr<__forward_list_node<_Tp>>>> {
        pointer_traits::pointer_to(self.__before_begin.p())
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __before_begin: __forward_begin_node::new() } }

    #[inline]
    pub unsafe fn __create_node(
        &self,
        __next: Ptr<__forward_list_node<_Tp>>,
        __args: Ptr<_Tp>,
    ) -> Ptr<__forward_list_node<_Tp>>
    where
        __allocation_guard<allocator<__forward_list_node<_Tp>>, __forward_list_node<_Tp>>: rt::Destroy,
        __forward_list_node<_Tp>: NewWithZone<Ptr<__forward_list_node<_Tp>>, false, (), (), (), false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__forward_list_node<_Tp>>, __forward_list_node<_Tp>>::construct(
                allocator::<__forward_list_node<_Tp>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_arg_2::<_, _, false>(guard.__get(), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__forward_list_node<_Tp>>>::construct_with_arg::<_, Ptr<_Tp>, _, _, 0, 0, false>(
            allocator::<__forward_list_node<_Tp>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }

    #[inline]
    pub unsafe fn __delete_node(&self, __node: Ptr<__forward_list_node<_Tp>>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__forward_list_node<_Tp>>>::deallocate(self.__before_begin.p().cast(), __node, 1);
    }

    pub unsafe fn destroy(&self) { self.clear(); }

    pub unsafe fn clear(&self) {
        let mut p = self.__before_begin_mut().__next;
        while !p.is_null() {
            let next = p.__next;
            self.__delete_node(p);
            p = next;
        }
        self.__before_begin_mut().m().__next = Ptr::null();
    }
}

impl<const N: i32> ForwardListBaseSourceTextModule<Handle_2<InState<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn __before_begin_mut(
        &self,
    ) -> Ptr<__forward_begin_node<Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>>> {
        pointer_traits::pointer_to(self.__before_begin.p())
    }

    #[inline]
    pub unsafe fn __before_begin(
        &self,
    ) -> Ptr<__forward_begin_node<Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>>> {
        pointer_traits::pointer_to(self.__before_begin.p())
    }

    #[inline]
    pub unsafe fn new(__a: ZoneAllocator<Handle_2<InState<SourceTextModule, N>>>) -> Self {
        Self { __before_begin: __forward_begin_node::new(), __alloc: ZoneAllocator::from_other(__a) }
    }

    #[inline]
    pub unsafe fn __create_node(
        &self,
        __next: Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>,
        __args: Ptr<Handle_2<InState<SourceTextModule, N>>>,
    ) -> Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>> {
        rt::local!(
            guard = __allocation_guard::<
                ZoneAllocator<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>,
                __forward_list_node<Handle_2<InState<SourceTextModule, N>>>,
            >::construct_2(self.__alloc, 1)
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_arg_2(guard.__get(), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>>::construct_with_arg::<_, Ptr<Handle_2<InState<SourceTextModule, N>>>, _, _, 0, 0, false>(self.__alloc.p(), guard.__get().__get_value(), *__args);
        guard.__release_ptr()
    }

    pub unsafe fn destroy(&self) { self.clear(); }

    pub unsafe fn clear(&self) { self.__before_begin_mut().m().__next = Ptr::null(); }
}

impl __forward_list_base<MessageDetails> {
    #[inline]
    pub unsafe fn __before_begin(&self) -> Ptr<__forward_begin_node<Ptr<__forward_list_node<MessageDetails>>>> {
        pointer_traits::pointer_to(self.__before_begin.p())
    }

    #[inline]
    pub unsafe fn __create_node_message_details(
        &self,
        __next: Ptr<__forward_list_node<MessageDetails>>,
        __args: Ptr<MessageDetails>,
    ) -> Ptr<__forward_list_node<MessageDetails>> {
        rt::object!(
            guard = AllocationGuardMessageDetails::construct(
                allocator::<__forward_list_node<MessageDetails>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_arg_2(guard.__get(), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__forward_list_node<MessageDetails>>>::construct_with_arg::<
            _,
            MessageDetails,
            _,
            _,
            0,
            0,
            false,
        >(
            allocator::<__forward_list_node<MessageDetails>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            __args,
        );
        guard.__release_ptr()
    }
}

impl<_Tp: Copy> CreateNode<_Tp, Ptr<_Tp>> for __forward_list_base<_Tp>
where
    __allocation_guard<allocator<__forward_list_node<_Tp>>, __forward_list_node<_Tp>>: rt::Destroy,
    __forward_list_node<_Tp>: NewWithZone<Ptr<__forward_list_node<_Tp>>, false, (), (), (), false>,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __next: Ptr<__forward_list_node<_Tp>>,
        __args: Ptr<_Tp>,
    ) -> Ptr<__forward_list_node<_Tp>> {
        __forward_list_base::<_Tp>::__create_node(self, __next, __args)
    }
}

rt::forward!(__forward_list_base<MessageDetails> as CreateNode<MessageDetails, MessageDetails>: __create_node(&self, __next: Ptr<__forward_list_node<MessageDetails>>, __args: Ptr<MessageDetails>) -> Ptr<__forward_list_node<MessageDetails>> = Self::__create_node_message_details);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list<_Tp, _Alloc = allocator<_Tp>, T = __forward_list_base<_Tp>> {
    pub base: T,
    pub _of: PhantomData<(_Tp, _Alloc)>,
}

rt::derives!([_Tp: Copy, _Alloc: Copy, T: Copy] forward_list<_Tp, _Alloc, T>, base: T);

pub type ForwardListAstRawString =
    forward_list<Ptr<AstRawString>, allocator<Ptr<AstRawString>>, __forward_list_base<Ptr<AstRawString>>>;

impl<_Tp: Copy> forward_list<_Tp, allocator<_Tp>, __forward_list_base<_Tp>> {
    #[inline]
    pub unsafe fn destroy(&self) { __forward_list_base::<_Tp>::destroy(self); }

    /// = default;
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __forward_list_base::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __forward_list_iterator<Ptr<__forward_list_node<_Tp>>> {
        __forward_list_iterator::from___forward_list_node(self.__before_begin_mut().__next)
    }

    pub unsafe fn emplace_front<_Args0: Copy>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        __forward_list_base<_Tp>: CreateNode<_Tp, _Args0>,
    {
        self.__before_begin_mut().m().__next = <__forward_list_base<_Tp> as CreateNode<_Tp, _Args0>>::__create_node(
            self,
            /* next = */ self.__before_begin_mut().__next,
            __args,
        );
        self.__before_begin_mut().__next.__get_value()
    }
}

pub type ForwardListSourceTextModuleEvaluating = forward_list<
    Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ZoneAllocator<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
    ForwardListBaseSourceTextModule<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
>;

impl<const N: i32>
    forward_list<
        Handle_2<InState<SourceTextModule, N>>,
        ZoneAllocator<Handle_2<InState<SourceTextModule, N>>>,
        ForwardListBaseSourceTextModule<Handle_2<InState<SourceTextModule, N>>>,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) {
        ForwardListBaseSourceTextModule::<Handle_2<InState<SourceTextModule, N>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> __forward_list_iterator<Ptr<__forward_list_node<Handle_2<InState<SourceTextModule, N>>>>> {
        __forward_list_iterator::from___forward_list_node(self.__before_begin_mut().__next)
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__before_begin().__next.is_null() }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<Handle_2<InState<SourceTextModule, N>>> {
        rt::check!(!self.empty(), __libcpp_verbose_abort(c"%s".as_ptr(), c"forward_list:776: libc++ Hardening assertion !empty() failed: forward_list::front called on an empty list\n".as_ptr() as *mut i8));
        self.__before_begin_mut().__next.__get_value()
    }

    #[inline]
    pub unsafe fn with_source_text_module(__a: ZoneAllocator<Handle_2<InState<SourceTextModule, N>>>) -> Self {
        Self { base: ForwardListBaseSourceTextModule::new(__a), _of: PhantomData }
    }

    pub unsafe fn push_front(&self, __v: Ptr<Handle_2<InState<SourceTextModule, N>>>) {
        self.__before_begin_mut().m().__next =
            self.__create_node(/* next = */ self.__before_begin_mut().__next, __v);
    }

    pub unsafe fn pop_front(&self) {
        rt::check!(!self.empty(), __libcpp_verbose_abort(c"%s".as_ptr(), c"forward_list:1126: libc++ Hardening assertion !empty() failed: forward_list::pop_front called on an empty list\n".as_ptr() as *mut i8));
        let p = self.__before_begin_mut().__next;
        self.__before_begin_mut().m().__next = p.__next;
    }
}

pub type ForwardListSourceTextModuleLinking = forward_list<
    Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ZoneAllocator<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
    ForwardListBaseSourceTextModule<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
>;

impl forward_list<MessageDetails> {
    #[inline]
    pub unsafe fn begin(&self) -> __forward_list_const_iterator {
        __forward_list_const_iterator::from_message_details(self.__before_begin().__next)
    }

    #[inline]
    pub unsafe fn end(&self) -> __forward_list_const_iterator { __forward_list_const_iterator::new(Ptr::null()) }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__before_begin().__next.is_null() }
}

impl<_Tp: Copy, _Alloc: Copy, T: Copy> forward_list<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn end_mut(&self) -> __forward_list_iterator<Ptr<__forward_list_node<_Tp>>> {
        __forward_list_iterator::new(Ptr::null())
    }
}

impl rt::Destroy for ForwardListAstRawString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForwardListAstRawString) { ForwardListAstRawString::destroy(&*this) }
}

pub trait CreateNode<_Tp, _Args0>: Sized {
    unsafe fn __create_node(
        &self,
        __next: Ptr<__forward_list_node<_Tp>>,
        __args: Ptr<_Tp>,
    ) -> Ptr<__forward_list_node<_Tp>>;
}

impl forward_list<HeapNumberRequest> {
    pub unsafe fn push_front(&self, __v: Ptr<HeapNumberRequest>) {
        self.__before_begin_mut().m().__next =
            self.__create_node(/* next = */ self.__before_begin_mut().__next, __v);
    }
}
