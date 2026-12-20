// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocation_guard::{
    __allocation_guard_13b1, __allocation_guard_1be3, __allocation_guard_1d64, __allocation_guard_689d,
    __allocation_guard_74e3, __allocation_guard_752a, __allocation_guard_9bf3, __allocation_guard_e806,
};
use crate::lib::__memory::allocator::{allocator, allocator_0473};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_387d, allocator_traits_5855, allocator_traits_82b2, allocator_traits_a09d,
    allocator_traits_a74d, allocator_traits_b719, allocator_traits_c78f,
};
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_T_43_e1d4b, __Cr___destroy_at_T_58_6f259};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_BasicBlockProfilerData;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::__Cr_vector_Value_ee7f6;
use crate::lib::list::{
    __Cr_op_ne_T_T_7f2bb, __list_const_iterator, __list_imp_BFEntry_ZoneAllocator_BFEntry,
    __list_imp_Bracket_ZoneAllocator_Bracket, __list_imp_BytecodeLabel_94ee, __list_imp_EntryBuilder_9422,
    __list_imp_Lookaround_ptr_f2d3, __list_imp_Request_allocator_Request, __list_imp_a14b, __list_imp_ba95,
    __list_imp_u32_ZoneAllocator_u32, __list_iterator, __list_node, __list_node_base,
    list_BFEntry_ZoneAllocator_BFEntry, list_Bracket_ZoneAllocator_Bracket, list_BytecodeLabel_bafd, list_EntryBuilder,
    list_Lookaround_ptr_fa1f, list_Request, list_d9b3, list_shared_ptr_AsyncStackTrace, list_u32_ZoneAllocator_u32,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_Bracket;
use crate::src::copies::lib::__memory::construct_at::{__construct_at_6790, __construct_at_998e};
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
use crate::src::regexp::regexp_ast::Lookaround;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl __list_node<u32> {
    #[inline]
    pub unsafe fn new___list_node_base_u32_void_ptr_ptr(
        __prev: *mut __list_node_base<u32>,
        __next: *mut __list_node_base<u32>,
    ) -> Self {
        Self { base: __list_node_base::<u32>::new(__prev, __next), __value_: 0 }
    }
}

impl __list_node<*mut Lookaround> {
    #[inline]
    pub unsafe fn new___list_node_base_Lookaround_ptr_void_ptr_ptr(
        __prev: *mut __list_node_base<*mut Lookaround>,
        __next: *mut __list_node_base<*mut Lookaround>,
    ) -> Self {
        Self {
            base: __list_node_base::<*mut Lookaround>::new(__prev, __next),
            __value_: std::ptr::null_mut::<Lookaround>(),
        }
    }
}

impl __list_imp_ba95 {
    #[inline]
    pub unsafe fn __create_node_shared_ptr_AsyncStackTrace(
        this: *mut Self,
        __prev: *mut __list_node_base<shared_ptr<AsyncStackTrace>>,
        __next: *mut __list_node_base<shared_ptr<AsyncStackTrace>>,
        __args: *mut shared_ptr<AsyncStackTrace>,
    ) -> *mut __list_node<shared_ptr<AsyncStackTrace>> {
        rt::local!(guard, __allocation_guard_1be3);
        __allocation_guard_1be3::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator_0473 { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<shared_ptr<AsyncStackTrace>>(
            __allocation_guard_1be3::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator_0473>::__Cr_construct_T_T_T_361_fe785::<AsyncStackTrace>(
            allocator_0473 { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<shared_ptr<AsyncStackTrace>>::__get_value(__allocation_guard_1be3::__get(guard)),
            __args,
        );
        __allocation_guard_1be3::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_d1f4_ptr(
        this: *mut Self,
        __node: *mut __list_node<shared_ptr<AsyncStackTrace>>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator_0473>::__Cr_destroy_T_T_372_d99d5::<AsyncStackTrace, *mut AsyncStackTrace>(
            allocator_0473 { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<shared_ptr<AsyncStackTrace>>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<shared_ptr<AsyncStackTrace>>(__node);
        allocator_traits::<allocator_0473>::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator_0473,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_e94e7(this: *mut Self) { Self::__Cr_clear_2bc87(this); }

    pub unsafe fn __Cr_clear_2bc87(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<shared_ptr<AsyncStackTrace>>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_d1f4_ptr(this, np);
            }
        }
    }
}

impl __list_imp_a14b {
    #[inline]
    pub unsafe fn __create_node_3143(
        this: *mut Self,
        __prev: *mut __list_node_base<unique_ptr_BasicBlockProfilerData>,
        __next: *mut __list_node_base<unique_ptr_BasicBlockProfilerData>,
        __args: *mut unique_ptr_BasicBlockProfilerData,
    ) -> *mut __list_node<unique_ptr_BasicBlockProfilerData> {
        rt::local!(guard, __allocation_guard_1d64);
        __allocation_guard_1d64::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<unique_ptr_BasicBlockProfilerData>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<unique_ptr_BasicBlockProfilerData>(
            __allocation_guard_1d64::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_5855::__Cr_construct_T_T_T_361_827cb::<BasicBlockProfilerData>(
            allocator::<__list_node<unique_ptr_BasicBlockProfilerData>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<unique_ptr_BasicBlockProfilerData>::__get_value(__allocation_guard_1d64::__get(guard)),
            __args,
        );
        __allocation_guard_1d64::__release_ptr(guard)
    }
}

impl __list_imp_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __create_node_u32(
        this: *mut Self,
        __prev: *mut __list_node_base<u32>,
        __next: *mut __list_node_base<u32>,
        __args: *mut u32,
    ) -> *mut __list_node<u32> {
        rt::local!(guard, __allocation_guard_13b1);
        __allocation_guard_13b1::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_6790(__allocation_guard_13b1::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a09d::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<__list_node<u32>>, u32>(
            &raw mut (*this).__node_alloc_,
            __list_node::<u32>::__get_value(__allocation_guard_13b1::__get(guard)),
            *__args,
        );
        __allocation_guard_13b1::__release_ptr(guard)
    }
}

impl __list_imp_Request_allocator_Request {
    #[inline]
    pub unsafe fn __create_node_Request(
        this: *mut Self,
        __prev: *mut __list_node_base<MemoryMeasurement_Request>,
        __next: *mut __list_node_base<MemoryMeasurement_Request>,
        __args: *mut MemoryMeasurement_Request,
    ) -> *mut __list_node<MemoryMeasurement_Request> {
        rt::local!(guard, __allocation_guard_e806);
        __allocation_guard_e806::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<MemoryMeasurement_Request>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<MemoryMeasurement_Request>(
            __allocation_guard_e806::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_b719::construct_Request_Request_0(
            allocator::<__list_node<MemoryMeasurement_Request>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<MemoryMeasurement_Request>::__get_value(__allocation_guard_e806::__get(guard)),
            __args,
        );
        __allocation_guard_e806::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_Request_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<MemoryMeasurement_Request>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_b719::destroy_Request_0(
            allocator::<__list_node<MemoryMeasurement_Request>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<MemoryMeasurement_Request>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<MemoryMeasurement_Request>(__node);
        allocator_traits_b719::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<MemoryMeasurement_Request>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_45281(this: *mut Self) { Self::__Cr_clear_22d99(this); }

    pub unsafe fn __Cr_clear_22d99(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<MemoryMeasurement_Request>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_Request_void_ptr_ptr(this, np);
            }
        }
    }
}

impl __list_imp_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn __create_node_Bracket_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<ControlEquivalence_Bracket>,
        __next: *mut __list_node_base<ControlEquivalence_Bracket>,
        __args: *const ControlEquivalence_Bracket,
    ) -> *mut __list_node<ControlEquivalence_Bracket> {
        rt::local!(guard, __allocation_guard_74e3);
        __allocation_guard_74e3::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<ControlEquivalence_Bracket>(
            __allocation_guard_74e3::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_c78f::__Cr_construct_T_T_T_361_6f243::<
            *mut ZoneAllocator<__list_node<ControlEquivalence_Bracket>>,
            ControlEquivalence_Bracket,
        >(
            &raw mut (*this).__node_alloc_,
            __list_node::<ControlEquivalence_Bracket>::__get_value(__allocation_guard_74e3::__get(guard)),
            __args,
        );
        __allocation_guard_74e3::__release_ptr(guard)
    }
}

impl __list_imp_BytecodeLabel_94ee {
    #[inline]
    pub unsafe fn __create_node_BytecodeLabel(
        this: *mut Self,
        __prev: *mut __list_node_base<BytecodeLabel>,
        __next: *mut __list_node_base<BytecodeLabel>,
        __args: *mut BytecodeLabel,
    ) -> *mut __list_node<BytecodeLabel> {
        rt::local!(guard, __allocation_guard_689d);
        __allocation_guard_689d::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<BytecodeLabel>(__allocation_guard_689d::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a74d::__Cr_construct_T_T_T_361_17111::<
            *mut ZoneAllocator<__list_node<BytecodeLabel>>,
            BytecodeLabel,
        >(
            &raw mut (*this).__node_alloc_,
            __list_node::<BytecodeLabel>::__get_value(__allocation_guard_689d::__get(guard)),
            *__args,
        );
        __allocation_guard_689d::__release_ptr(guard)
    }
}

impl __list_imp_Lookaround_ptr_f2d3 {
    #[inline]
    pub unsafe fn __create_node_Lookaround_ptr_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<*mut Lookaround>,
        __next: *mut __list_node_base<*mut Lookaround>,
        __args: *const *mut Lookaround,
    ) -> *mut __list_node<*mut Lookaround> {
        rt::local!(guard, __allocation_guard_752a);
        __allocation_guard_752a::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_998e(__allocation_guard_752a::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_387d::__Cr_construct_T_T_T_361_17111::<
            *mut ZoneAllocator<__list_node<*mut Lookaround>>,
            *mut Lookaround,
        >(
            &raw mut (*this).__node_alloc_,
            __list_node::<*mut Lookaround>::__get_value(__allocation_guard_752a::__get(guard)),
            *__args,
        );
        __allocation_guard_752a::__release_ptr(guard)
    }
}

impl __list_imp_EntryBuilder_9422 {
    #[inline]
    pub unsafe fn __create_node_i32_ref_i32_vector_Value(
        this: *mut Self,
        __prev: *mut __list_node_base<DebugSideTableBuilder_EntryBuilder>,
        __next: *mut __list_node_base<DebugSideTableBuilder_EntryBuilder>,
        __args: *const i32,
        __args_4: *mut i32,
        __args_5: *mut __Cr_vector_Value_ee7f6,
    ) -> *mut __list_node<DebugSideTableBuilder_EntryBuilder> {
        rt::local!(guard, __allocation_guard_9bf3);
        __allocation_guard_9bf3::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<DebugSideTableBuilder_EntryBuilder>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<DebugSideTableBuilder_EntryBuilder>(
            __allocation_guard_9bf3::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_82b2::construct_EntryBuilder_ptr(
            allocator::<__list_node<DebugSideTableBuilder_EntryBuilder>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<DebugSideTableBuilder_EntryBuilder>::__get_value(__allocation_guard_9bf3::__get(guard)),
            *__args,
            *__args_4,
            __args_5,
        );
        __allocation_guard_9bf3::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node___list_node_EntryBuilder_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<DebugSideTableBuilder_EntryBuilder>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_82b2::destroy_EntryBuilder_ptr(
            allocator::<__list_node<DebugSideTableBuilder_EntryBuilder>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<DebugSideTableBuilder_EntryBuilder>::__get_value(__node),
        );
        __Cr___destroy_at_T_58_6f259::<DebugSideTableBuilder_EntryBuilder>(__node);
        allocator_traits_82b2::__Cr_deallocate_T_T_usize_3a201(
            &raw mut (*this).__end_ as *mut allocator<__list_node<DebugSideTableBuilder_EntryBuilder>>,
            __node,
            1,
        );
    }

    pub unsafe fn __Cr_dtor_0686b(this: *mut Self) { Self::__Cr_clear_1e3a0(this); }

    pub unsafe fn __Cr_clear_1e3a0(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<DebugSideTableBuilder_EntryBuilder>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_EntryBuilder_void_ptr_ptr(this, np);
            }
        }
    }
}

impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __delete_node___list_node_BFEntry_void_ptr_ptr(
        this: *mut Self,
        __node: *mut __list_node<FilterGroupsCompileVisitor_BFEntry>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        __Cr___destroy_at_T_58_6f259::<FilterGroupsCompileVisitor_BFEntry>(__node);
    }

    pub unsafe fn __Cr_dtor_221cb(this: *mut Self) { Self::__Cr_clear_f02e0(this); }

    pub unsafe fn __Cr_clear_f02e0(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<FilterGroupsCompileVisitor_BFEntry>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node___list_node_BFEntry_void_ptr_ptr(this, np);
            }
        }
    }
}

impl list_shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn __Cr_dtor_222a0(this: *mut Self) { __list_imp_ba95::__Cr_dtor_e94e7(this as *mut __list_imp_ba95); }

    #[inline]
    pub unsafe fn __Cr_clear_fdff8(this: *mut Self) { __list_imp_ba95::__Cr_clear_2bc87(this as *mut __list_imp_ba95); }

    pub unsafe fn push_back_shared_ptr_AsyncStackTrace_ref(this: *mut Self, __x: *mut shared_ptr<AsyncStackTrace>) {
        let node = __list_imp_ba95::__create_node_shared_ptr_AsyncStackTrace(
            this as *mut __list_imp_ba95,
            /* prev = */ std::ptr::null_mut::<__list_node_base<shared_ptr<AsyncStackTrace>>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<shared_ptr<AsyncStackTrace>>>(),
            __x,
        );
        let nl = __list_node::<shared_ptr<AsyncStackTrace>>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_front_6967a(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_ba95::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_ba95::__delete_node___list_node_d1f4_ptr(
            this as *mut __list_imp_ba95,
            __list_node_base::<shared_ptr<AsyncStackTrace>>::__as_node(n),
        );
    }
}

impl list_Request {
    #[inline]
    pub unsafe fn __Cr_dtor_23874(this: *mut Self) {
        __list_imp_Request_allocator_Request::__Cr_dtor_45281(this as *mut __list_imp_Request_allocator_Request);
    }

    #[inline]
    pub unsafe fn __Cr_clear_88021(this: *mut Self) {
        __list_imp_Request_allocator_Request::__Cr_clear_22d99(this as *mut __list_imp_Request_allocator_Request);
    }

    #[inline]
    pub unsafe fn op_assign_list_Request_ref(this: *mut Self, __c: *mut Self) -> *mut Self {
        Self::__move_assign_list_Request_ref(this, __c, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __move_assign_list_Request_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_clear_88021(this);
        __list_imp_Request_allocator_Request::__move_assign_alloc(
            this as *mut __list_imp_Request_allocator_Request,
            __c as *mut __list_imp_Request_allocator_Request,
        );
        Self::splice(this, __list_const_iterator::<MemoryMeasurement_Request>::__Cr_new_T_0113b(Self::end(this)), __c);
    }

    pub unsafe fn push_back_Request_ref(this: *mut Self, __x: *mut MemoryMeasurement_Request) {
        let node = __list_imp_Request_allocator_Request::__create_node_Request(
            this as *mut __list_imp_Request_allocator_Request,
            /* prev = */ std::ptr::null_mut::<__list_node_base<MemoryMeasurement_Request>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<MemoryMeasurement_Request>>(),
            __x,
        );
        let nl = __list_node::<MemoryMeasurement_Request>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_front_de5e0(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_Request_allocator_Request::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_Request_allocator_Request::__delete_node___list_node_Request_void_ptr_ptr(
            this as *mut __list_imp_Request_allocator_Request,
            __list_node_base::<MemoryMeasurement_Request>::__as_node(n),
        );
    }
}

impl list_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_9799c(this: *mut Self) {
        __list_imp_BFEntry_ZoneAllocator_BFEntry::__Cr_dtor_221cb(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
        );
    }

    pub unsafe fn __Cr_pop_front_e4837(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_BFEntry_ZoneAllocator_BFEntry::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_imp_BFEntry_ZoneAllocator_BFEntry::__delete_node___list_node_BFEntry_void_ptr_ptr(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
            __list_node_base::<FilterGroupsCompileVisitor_BFEntry>::__as_node(n),
        );
    }
}

impl list_EntryBuilder {
    #[inline]
    pub unsafe fn __Cr_dtor_e090f(this: *mut Self) {
        __list_imp_EntryBuilder_9422::__Cr_dtor_0686b(this as *mut __list_imp_EntryBuilder_9422);
    }

    pub unsafe fn emplace_back_i32_ref_i32_vector_Value(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut i32,
        __args_3: *mut __Cr_vector_Value_ee7f6,
    ) -> *mut DebugSideTableBuilder_EntryBuilder {
        let node = __list_imp_EntryBuilder_9422::__create_node_i32_ref_i32_vector_Value(
            this as *mut __list_imp_EntryBuilder_9422,
            /* prev = */ std::ptr::null_mut::<__list_node_base<DebugSideTableBuilder_EntryBuilder>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<DebugSideTableBuilder_EntryBuilder>>(),
            __args,
            __args_2,
            __args_3,
        );
        let nl = __list_node::<DebugSideTableBuilder_EntryBuilder>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<DebugSideTableBuilder_EntryBuilder>::__get_value(node)
    }
}

impl list_Bracket_ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base<ControlEquivalence_Bracket>,
        __f: *mut __list_node_base<ControlEquivalence_Bracket>,
        __l: *mut __list_node_base<ControlEquivalence_Bracket>,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }

    pub unsafe fn push_back_Bracket_ref(this: *mut Self, __x: *const ControlEquivalence_Bracket) {
        let node = __list_imp_Bracket_ZoneAllocator_Bracket::__create_node_Bracket_ref(
            this as *mut __list_imp_Bracket_ZoneAllocator_Bracket,
            /* prev = */ std::ptr::null_mut::<__list_node_base<ControlEquivalence_Bracket>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<ControlEquivalence_Bracket>>(),
            __x,
        );
        let nl = __list_node::<ControlEquivalence_Bracket>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<ControlEquivalence_Bracket>,
    ) -> __list_iterator<ControlEquivalence_Bracket> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<ControlEquivalence_Bracket>(__p, __list_const_iterator::<ControlEquivalence_Bracket>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __list_imp_Bracket_ZoneAllocator_Bracket::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __list_iterator::<ControlEquivalence_Bracket>::new(r)
    }

    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator<ControlEquivalence_Bracket>, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __list_imp_Bracket_ZoneAllocator_Bracket::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }
}

impl list_Lookaround_ptr_fa1f {
    pub unsafe fn push_back_Lookaround_ptr_ref(this: *mut Self, __x: *const *mut Lookaround) {
        let node = __list_imp_Lookaround_ptr_f2d3::__create_node_Lookaround_ptr_ref(
            this as *mut __list_imp_Lookaround_ptr_f2d3,
            /* prev = */ std::ptr::null_mut::<__list_node_base<*mut Lookaround>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<*mut Lookaround>>(),
            __x,
        );
        let nl = __list_node::<*mut Lookaround>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_front_9736a(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end_.__next_;
        __list_imp_Lookaround_ptr_f2d3::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
    }
}

impl list_d9b3 {
    pub unsafe fn push_back_unique_ptr_BasicBlockProfilerData_ref(
        this: *mut Self,
        __x: *mut unique_ptr_BasicBlockProfilerData,
    ) {
        let node = __list_imp_a14b::__create_node_3143(
            this as *mut __list_imp_a14b,
            /* prev = */ std::ptr::null_mut::<__list_node_base<unique_ptr_BasicBlockProfilerData>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<unique_ptr_BasicBlockProfilerData>>(),
            __x,
        );
        let nl = __list_node::<unique_ptr_BasicBlockProfilerData>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_u32_ZoneAllocator_u32 {
    pub unsafe fn push_back_u32_ref(this: *mut Self, __x: *mut u32) {
        let node = __list_imp_u32_ZoneAllocator_u32::__create_node_u32(
            this as *mut __list_imp_u32_ZoneAllocator_u32,
            /* prev = */ std::ptr::null_mut::<__list_node_base<u32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<u32>>(),
            __x,
        );
        let nl = __list_node::<u32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}

impl list_BytecodeLabel_bafd {
    pub unsafe fn emplace_back_BytecodeLabel(this: *mut Self, __args: *mut BytecodeLabel) -> *mut BytecodeLabel {
        let node = __list_imp_BytecodeLabel_94ee::__create_node_BytecodeLabel(
            this as *mut __list_imp_BytecodeLabel_94ee,
            /* prev = */ std::ptr::null_mut::<__list_node_base<BytecodeLabel>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<BytecodeLabel>>(),
            __args,
        );
        let nl = __list_node::<BytecodeLabel>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<BytecodeLabel>::__get_value(node)
    }
}
