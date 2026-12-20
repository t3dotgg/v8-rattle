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
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::{allocator, allocator_pair_i8_const_i8_ptr, allocator_pair_unique_ptr_Task_TimeTicks};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_T_43_e1d4b;
use crate::lib::__memory::pointer_traits::pointer_traits;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_u16;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7};
use crate::src::base::platform::time::TimeTicks;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::allocator_tuple_u8_ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_59c5, tuple_5bd2, tuple_ElementOfImplCorpusType_u8, tuple_d73d, tuple_f893, tuple_string_CopyableAny,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_2842;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_09ab;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::ThreadWithNewIsolate;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocation_guard::__allocation_guard_2ab4;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::allocator_shared_ptr_AsyncStackTrace;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator_traits::allocator_traits_a5f4;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_BasicBlockProfilerData;
#[cfg(feature = "v8")]
use crate::lib::variant::variant_i8_ElementOfImplCorpusType;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalence_Bracket;
#[cfg(feature = "v8")]
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_label::BytecodeLabel;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Lookaround;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base<_Tp> {
    pub __prev_: *mut __list_node_base<_Tp>,
    pub __next_: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __list_node_base_pair_i8_const_i8_ptr_void_ptr = __list_node_base<pair<i8, *const i8>>;

pub type __list_node_base_d8c2 = __list_node_base<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>;

#[cfg(feature = "v8")]
pub type __list_node_base_4327 = __list_node_base<shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>>;

#[cfg(feature = "unittests")]
pub type __list_node_base_50e2 = __list_node_base<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

impl<_Tp: Copy> __list_node_base<_Tp> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__prev_ = Self::__self(this);
        (*this).__next_ = Self::__self(this);
    }

    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self {
        Self { __prev_: __prev, __next_: __next, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __self(this: *mut Self) -> *mut Self {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(this)
    }

    #[inline]
    pub unsafe fn __as_node(this: *mut Self) -> *mut __list_node<_Tp> {
        pointer_traits::<*mut __list_node<_Tp>>::pointer_to(this as *mut __list_node<_Tp>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node<_Tp> {
    pub base: __list_node_base<_Tp>,
    pub __value_: _Tp,
}

pub type __list_node_pair_i8_const_i8_ptr_void_ptr = __list_node<pair<i8, *const i8>>;

pub type __list_node_261e = __list_node<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>;

#[cfg(feature = "v8")]
pub type __list_node_d1f4 = __list_node<shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>>;

#[cfg(feature = "unittests")]
pub type __list_node_a585 = __list_node<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

impl<_Tp: Copy> __list_node<_Tp> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut _Tp { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn __Cr_new_T_T_0facb(__prev: *mut __list_node_base<_Tp>, __next: *mut __list_node_base<_Tp>) -> Self {
        Self { base: __list_node_base::<_Tp>::new(__prev, __next), __value_: rt::room::<_Tp>() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base<_Tp> {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(this as *mut __list_node_base<_Tp>)
    }
}

impl __list_node<usize> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_62763(
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
    ) -> Self {
        Self { base: __list_node_base::<usize>::new(__prev, __next), __value_: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator<_Tp> {
    pub __ptr_: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __list_iterator_pair_i8_const_i8_ptr_void_ptr = __list_iterator<pair<i8, *const i8>>;

pub type __list_iterator_d5db = __list_iterator<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>;

#[cfg(feature = "unittests")]
pub type __list_iterator_c9d6 = __list_iterator<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

impl<_Tp: Copy> __list_iterator<_Tp> {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base<_Tp>) -> Self { Self { __ptr_: __p, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_deref(self) -> *mut _Tp {
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node(self.__ptr_))
    }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut _Tp {
        pointer_traits::<*mut _Tp>::pointer_to(__list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node(
            self.__ptr_,
        )))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__prev_;
        this
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_c726f<_Tp: Copy>(__x: __list_iterator<_Tp>, __y: __list_iterator<_Tp>) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_62e59<_Tp: Copy>(__x: __list_iterator<_Tp>, __y: __list_iterator<_Tp>) -> bool {
    !__Cr_op_eq_T_T_c726f::<_Tp>(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator<_Tp> {
    pub __ptr_: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __list_const_iterator_pair_i8_const_i8_ptr_void_ptr = __list_const_iterator<pair<i8, *const i8>>;

pub type __list_const_iterator_ae61 = __list_const_iterator<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>>;

#[cfg(feature = "unittests")]
pub type __list_const_iterator_d148 =
    __list_const_iterator<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

impl<_Tp: Copy> __list_const_iterator<_Tp> {
    #[inline]
    pub unsafe fn __Cr_new_T_93119(__p: *mut __list_node_base<_Tp>) -> Self {
        Self { __ptr_: __p, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_0113b(__p: __list_iterator<_Tp>) -> Self {
        Self { __ptr_: __p.__ptr_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_deref(self) -> *const _Tp {
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node(self.__ptr_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*(*this).__ptr_).__next_;
        this
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_8632d<_Tp: Copy>(
    __x: __list_const_iterator<_Tp>,
    __y: __list_const_iterator<_Tp>,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_7f2bb<_Tp: Copy>(
    __x: __list_const_iterator<_Tp>,
    __y: __list_const_iterator<_Tp>,
) -> bool {
    !__Cr_op_eq_T_T_8632d::<_Tp>(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___list_imp_4eb0f<_Tp, _Alloc> {
    pub __end_: __list_node_base<_Tp>,
    pub __size_: usize,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type __list_imp_CopyableAny_6082 = __Cr___list_imp_4eb0f<CopyableAny, allocator<CopyableAny>>;

pub type __list_imp_e803 = __Cr___list_imp_4eb0f<ElementOfImplCorpusType, allocator<usize>>;

pub type __list_imp_i32_allocator_i32 = __Cr___list_imp_4eb0f<i32, allocator<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___list_imp_3a807<_Tp, _Alloc, T> {
    pub __end_: __list_node_base<_Tp>,
    pub __size_: usize,
    pub __node_alloc_: T,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type __list_imp_i32_RecyclingZoneAllocator_i32 =
    __Cr___list_imp_3a807<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type __list_imp_i32_ZoneIntAllocator =
    __Cr___list_imp_3a807<i32, ZoneAllocator<i32>, ZoneAllocator<__list_node<i32>>>;

pub type __list_imp_de39 = __Cr___list_imp_4eb0f<pair<i8, *const i8>, allocator_pair_i8_const_i8_ptr>;

pub type __list_imp_3610 =
    __Cr___list_imp_4eb0f<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>, allocator_pair_unique_ptr_Task_TimeTicks>;

#[cfg(feature = "v8")]
pub type __list_imp_ba95 =
    __Cr___list_imp_4eb0f<shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>, allocator_shared_ptr_AsyncStackTrace>;

pub type __list_imp_tuple_i8_allocator_tuple_i8 =
    __Cr___list_imp_4eb0f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type __list_imp_db33 = __Cr___list_imp_4eb0f<tuple_59c5, allocator<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type __list_imp_855a =
    __Cr___list_imp_4eb0f<tuple_ElementOfImplCorpusType_u8, allocator<tuple_ElementOfImplCorpusType_u8>>;

#[cfg(feature = "unittests")]
pub type __list_imp_1810 = __Cr___list_imp_4eb0f<tuple_5bd2, allocator<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type __list_imp_0235 = __Cr___list_imp_4eb0f<tuple_string_CopyableAny, allocator<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __list_imp_1336 = __Cr___list_imp_4eb0f<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type __list_imp_fa9e =
    __Cr___list_imp_4eb0f<__Cr_tuple_39ed7<variant_09ab>, allocator<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type __list_imp_a91d = __Cr___list_imp_4eb0f<tuple_d73d, allocator<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type __list_imp_1b65 = __Cr___list_imp_4eb0f<tuple_f893, allocator<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type __list_imp_03d3 = __Cr___list_imp_4eb0f<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    allocator_tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type __list_imp_a14b =
    __Cr___list_imp_4eb0f<unique_ptr_BasicBlockProfilerData, allocator<unique_ptr_BasicBlockProfilerData>>;

pub type __list_imp_vector_u16_allocator_vector_u16 = __Cr___list_imp_4eb0f<vector_u16, allocator<vector_u16>>;

#[cfg(feature = "v8")]
pub type __list_imp_u32_ZoneAllocator_u32 =
    __Cr___list_imp_3a807<u32, ZoneAllocator<u32>, ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type __list_imp_Request_allocator_Request =
    __Cr___list_imp_4eb0f<MemoryMeasurement_Request, allocator<MemoryMeasurement_Request>>;

#[cfg(feature = "mksnapshot")]
pub type __list_imp_RootIndex_allocator_RootIndex = __Cr___list_imp_4eb0f<RootIndex, allocator<u16>>;

#[cfg(feature = "builtins")]
pub type __list_imp_3857 = __Cr___list_imp_4eb0f<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>;

#[cfg(feature = "v8")]
pub type __list_imp_Bracket_ZoneAllocator_Bracket = __Cr___list_imp_3a807<
    ControlEquivalence_Bracket,
    ZoneAllocator<ControlEquivalence_Bracket>,
    ZoneAllocator<__list_node<ControlEquivalence_Bracket>>,
>;

#[cfg(feature = "v8")]
pub type __list_imp_BytecodeLabel_94ee =
    __Cr___list_imp_3a807<BytecodeLabel, ZoneAllocator<BytecodeLabel>, ZoneAllocator<__list_node<BytecodeLabel>>>;

#[cfg(feature = "v8")]
pub type __list_imp_BFEntry_ZoneAllocator_BFEntry = __Cr___list_imp_3a807<
    FilterGroupsCompileVisitor_BFEntry,
    ZoneAllocator<FilterGroupsCompileVisitor_BFEntry>,
    ZoneAllocator<__list_node<FilterGroupsCompileVisitor_BFEntry>>,
>;

#[cfg(feature = "v8")]
pub type __list_imp_Lookaround_ptr_f2d3 =
    __Cr___list_imp_3a807<*mut Lookaround, ZoneAllocator<*mut Lookaround>, ZoneAllocator<__list_node<*mut Lookaround>>>;

#[cfg(feature = "torque_base")]
pub type __list_imp_Block_allocator_Block = __Cr___list_imp_4eb0f<Block, allocator<Block>>;

#[cfg(feature = "v8")]
pub type __list_imp_EntryBuilder_9422 =
    __Cr___list_imp_4eb0f<DebugSideTableBuilder_EntryBuilder, allocator<DebugSideTableBuilder_EntryBuilder>>;

#[cfg(feature = "unittests")]
pub type __list_imp_JumpTablePatcher_cbab = __Cr___list_imp_4eb0f<JumpTablePatcher, allocator<JumpTablePatcher>>;

#[cfg(feature = "unittests")]
pub type __list_imp_JumpTableRunner_d294 = __Cr___list_imp_4eb0f<JumpTableRunner, allocator<JumpTableRunner>>;

#[cfg(feature = "unittests")]
pub type __list_imp_6d90 = __Cr___list_imp_4eb0f<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>;

impl<_Tp: Copy, _Alloc: Copy> __Cr___list_imp_4eb0f<_Tp, _Alloc> {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base<_Tp> {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(
            &raw const (*this).__end_ as *mut __list_node_base<_Tp>,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    /// Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base<_Tp>, __l: *mut __list_node_base<_Tp>) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl<_Tp: Copy, _Alloc: Copy, T: Copy> __Cr___list_imp_3a807<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base<_Tp> {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(
            &raw const (*this).__end_ as *mut __list_node_base<_Tp>,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> { __list_iterator::<_Tp>::new((*this).__end_.__next_) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __list_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base<_Tp>, __l: *mut __list_node_base<_Tp>) {
        (*(*__f).__prev_).__next_ = (*__l).__next_;
        (*(*__l).__next_).__prev_ = (*__f).__prev_;
    }
}

impl<_Tp: Copy> __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> { __list_iterator::<_Tp>::new((*this).__end_.__next_) }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_const_iterator::<_Tp>::__Cr_new_T_93119((*this).__end_.__next_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __list_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_const_iterator::<_Tp>::__Cr_new_T_93119(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(integral_constant<bool>));
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn __Cr___create_node_T_T_T_559_02c23(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        rt::local!(guard, __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>);
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<_Tp>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::__Cr_construct_T_T_T_361_17111::<
            allocator<__list_node<_Tp>>,
            _Tp,
        >(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            *__args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___create_node_T_T_T_559_17945(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *const _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        rt::local!(guard, __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>);
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<_Tp>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::__Cr_construct_T_T_T_361_17111::<
            allocator<__list_node<_Tp>>,
            _Tp,
        >(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            *__args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___create_node_T_T_T_559_26d8d(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *const _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        rt::local!(guard, __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>);
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<_Tp>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::__Cr_construct_T_T_T_361_6f243::<
            allocator<__list_node<_Tp>>,
            _Tp,
        >(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            __args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___create_node_T_T_T_559_83b39(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        rt::local!(guard, __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>);
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<_Tp>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<__list_node<_Tp>>,
            _Tp,
        >(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            __args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<_Tp>>>::__Cr_deallocate_T_T_usize_3a201(
            this as *mut allocator<__list_node<_Tp>>,
            __node,
            1,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {}

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __list_node_base::<_Tp>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, __a: allocator<__list_node<_Tp>>) {
        __list_node_base::<_Tp>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
    }

    pub unsafe fn __Cr_dtor_487ab(this: *mut Self) { Self::__Cr_clear_ef289(this); }

    pub unsafe fn __Cr_clear_ef289(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            while f != l {
                let np = __list_node_base::<_Tp>::__as_node(f);
                f = (*f).__next_;
                Self::__delete_node(this, np);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl __list_imp_BFEntry_ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn __create_node<T: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<FilterGroupsCompileVisitor_BFEntry>,
        __next: *mut __list_node_base<FilterGroupsCompileVisitor_BFEntry>,
        __args: *mut *mut T,
    ) -> *mut __list_node<FilterGroupsCompileVisitor_BFEntry> {
        rt::local!(guard, __allocation_guard_2ab4);
        __allocation_guard_2ab4::__Cr_ctor_T_usize_52_ba70f(guard, (*this).__node_alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __Cr___construct_at_T_T_T_43_e1d4b::<FilterGroupsCompileVisitor_BFEntry>(
            __allocation_guard_2ab4::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_a5f4::construct_ZoneAllocator___list_node_BFEntry_void_ptr_ref::<T>(
            &raw mut (*this).__node_alloc_,
            __list_node::<FilterGroupsCompileVisitor_BFEntry>::__get_value(__allocation_guard_2ab4::__get(guard)),
            *__args,
        );
        __allocation_guard_2ab4::__release_ptr(guard)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr___list_imp_3a807<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator<_Tp>) {
        __list_node_base::<_Tp>::ctor(&raw mut (*this).__end_);
        (*this).__size_ = 0;
        (*this).__node_alloc_ = ZoneAllocator::<__list_node<_Tp>>::new_T::<_Tp>(__a);
    }

    pub unsafe fn __Cr_dtor_2b5b7(this: *mut Self) { Self::__Cr_clear_c0521(this); }

    pub unsafe fn __Cr_clear_c0521(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end_.__next_;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev_);
            (*this).__size_ = 0;
            f = l;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_list_f801f<_Tp, _Alloc> {
    pub base: __Cr___list_imp_4eb0f<_Tp, _Alloc>,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type list_CopyableAny = __Cr_list_f801f<CopyableAny, allocator<CopyableAny>>;

pub type list_ElementOfImplCorpusType = __Cr_list_f801f<ElementOfImplCorpusType, allocator<usize>>;

impl<_Tp: Copy> __Cr_list_f801f<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_abdb5(this: *mut Self) {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr_dtor_487ab(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::ctor(this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::empty(this as *const __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::begin(this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::begin_const(
            this as *const __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::end(this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::end_const(
            this as *const __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end_.__next_))
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end_.__prev_))
    }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base<_Tp>,
        __f: *mut __list_node_base<_Tp>,
        __l: *mut __list_node_base<_Tp>,
    ) {
        (*(*__p).__prev_).__next_ = __f;
        (*__f).__prev_ = (*__p).__prev_;
        (*__p).__prev_ = __l;
        (*__l).__next_ = __p;
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_ctor_T_f7d39(this: *mut Self, __c: *const Self)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::ctor_T(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            allocator_traits::<allocator<__list_node<_Tp>>>::select_on_container_copy_construction(allocator::<
                __list_node<_Tp>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<_Tp>(i, e) {
            Self::__Cr_push_back_T_14fb5(this, i.op_deref());
            __list_const_iterator::<_Tp>::op_inc(&raw mut i);
        }
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_ctor_T_c76db(this: *mut Self, __c: *const Self)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::ctor_T(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            allocator_traits::<allocator<__list_node<_Tp>>>::select_on_container_copy_construction(allocator::<
                __list_node<_Tp>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while __Cr_op_ne_T_T_7f2bb::<_Tp>(i, e) {
            Self::__Cr_push_back_T_3b847(this, i.op_deref());
            __list_const_iterator::<_Tp>::op_inc(&raw mut i);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_4486f(this: *mut Self, __c: *mut Self) {
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::ctor_T(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            *(&raw mut (*__c).base as *mut allocator<__list_node<_Tp>>),
        );
        Self::splice(this, __list_const_iterator::<_Tp>::__Cr_new_T_0113b(Self::end(this)), __c);
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_push_back_T_14fb5(this: *mut Self, __x: *const _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr___create_node_T_T_T_559_17945(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_push_back_T_3b847(this: *mut Self, __x: *const _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr___create_node_T_T_T_559_26d8d(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    #[cfg(feature = "testing")]
    pub unsafe fn __Cr_push_back_T_f90a5(this: *mut Self, __x: *mut _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr___create_node_T_T_T_559_02c23(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_push_back_T_f3efd(this: *mut Self, __x: *mut _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr___create_node_T_T_T_559_83b39(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_insert_T_T_13995(
        this: *mut Self,
        __p: __list_const_iterator<_Tp>,
        __x: *mut _Tp,
    ) -> __list_iterator<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr___create_node_T_T_T_559_02c23(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<_Tp>::new(nl)
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_insert_T_T_ade91(
        this: *mut Self,
        __p: __list_const_iterator<_Tp>,
        __x: *mut _Tp,
    ) -> __list_iterator<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__Cr___create_node_T_T_T_559_83b39(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes(__p.__ptr_, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_iterator::<_Tp>::new(nl)
    }

    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator<_Tp>) -> __list_iterator<_Tp> {
        rt::check!(__Cr_op_ne_T_T_7f2bb::<_Tp>(__p, __list_const_iterator::<_Tp>::__Cr_new_T_0113b(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr_;
        let r = (*n).__next_;
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        (*this).base.__size_ = (*this).base.__size_.wrapping_sub(1);
        __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__delete_node(
            this as *mut __Cr___list_imp_4eb0f<_Tp, allocator<_Tp>>,
            __list_node_base::<_Tp>::__as_node(n),
        );
        __list_iterator::<_Tp>::new(r)
    }

    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator<_Tp>, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end_.__next_;
            let l = (*__c).base.__end_.__prev_;
            __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr_, f, l);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add((*__c).base.__size_);
            (*__c).base.__size_ = 0;
        }
    }

    pub unsafe fn splice_T(
        this: *mut Self,
        __p: __list_const_iterator<_Tp>,
        __c: *mut Self,
        __i: __list_const_iterator<_Tp>,
    ) {
        if __p.__ptr_ != __i.__ptr_ && __p.__ptr_ != (*__i.__ptr_).__next_ {
            let f = __i.__ptr_;
            __Cr___list_imp_4eb0f::<_Tp, allocator<_Tp>>::__unlink_nodes(f, f);
            Self::__link_nodes(__p.__ptr_, f, f);
            (*__c).base.__size_ = (*__c).base.__size_.wrapping_sub(1);
            (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        }
    }
}

pub type list_i32 = __Cr_list_f801f<i32, allocator<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_list_d117f<_Tp, _Alloc, T> {
    pub base: __Cr___list_imp_3a807<_Tp, _Alloc, T>,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type list_i32_RecyclingZoneAllocator_i32 =
    __Cr_list_d117f<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type list_i32_ZoneIntAllocator = __Cr_list_d117f<i32, ZoneAllocator<i32>, ZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_list_d117f<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6f07f(this: *mut Self) {
        __Cr___list_imp_3a807::<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>::__Cr_dtor_2b5b7(
            this as *mut __Cr___list_imp_3a807<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneAllocator<_Tp>) {
        __Cr___list_imp_3a807::<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>::ctor(
            this as *mut __Cr___list_imp_3a807<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>,
            __a,
        );
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___list_imp_3a807::<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>::empty(
            this as *const __Cr___list_imp_3a807<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>,
        )
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end_.__next_))
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end_.__prev_))
    }
}

pub type list_pair_i8_const_i8_ptr = __Cr_list_f801f<pair<i8, *const i8>, allocator_pair_i8_const_i8_ptr>;

pub type list_pair_unique_ptr_Task_TimeTicks =
    __Cr_list_f801f<pair<__Cr_unique_ptr_Task_abff1, TimeTicks>, allocator_pair_unique_ptr_Task_TimeTicks>;

#[cfg(feature = "v8")]
pub type list_shared_ptr_AsyncStackTrace =
    __Cr_list_f801f<shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>, allocator_shared_ptr_AsyncStackTrace>;

pub type list_tuple_i8 = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type list_db77 = __Cr_list_f801f<tuple_59c5, allocator<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type list_tuple_ElementOfImplCorpusType_u8 =
    __Cr_list_f801f<tuple_ElementOfImplCorpusType_u8, allocator<tuple_ElementOfImplCorpusType_u8>>;

#[cfg(feature = "unittests")]
pub type list_6dd3 = __Cr_list_f801f<tuple_5bd2, allocator<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type list_tuple_string_CopyableAny = __Cr_list_f801f<tuple_string_CopyableAny, allocator<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type list_ff33 = __Cr_list_f801f<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type list_98dd = __Cr_list_f801f<__Cr_tuple_39ed7<variant_09ab>, allocator<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type list_c7b7 = __Cr_list_f801f<tuple_d73d, allocator<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type list_c801 = __Cr_list_f801f<tuple_f893, allocator<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type list_tuple_u8_ElementOfImplCorpusType = __Cr_list_f801f<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    allocator_tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type list_d9b3 = __Cr_list_f801f<unique_ptr_BasicBlockProfilerData, allocator<unique_ptr_BasicBlockProfilerData>>;

pub type list_vector_u16 = __Cr_list_f801f<vector_u16, allocator<vector_u16>>;

#[cfg(feature = "v8")]
pub type list_u32_ZoneAllocator_u32 = __Cr_list_d117f<u32, ZoneAllocator<u32>, ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type list_Request = __Cr_list_f801f<MemoryMeasurement_Request, allocator<MemoryMeasurement_Request>>;

#[cfg(feature = "mksnapshot")]
pub type list_RootIndex = __Cr_list_f801f<RootIndex, allocator<u16>>;

#[cfg(feature = "builtins")]
pub type list_CodeAssemblerLabel = __Cr_list_f801f<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>;

#[cfg(feature = "v8")]
pub type list_Bracket_ZoneAllocator_Bracket = __Cr_list_d117f<
    ControlEquivalence_Bracket,
    ZoneAllocator<ControlEquivalence_Bracket>,
    ZoneAllocator<__list_node<ControlEquivalence_Bracket>>,
>;

#[cfg(feature = "v8")]
pub type list_BytecodeLabel_bafd =
    __Cr_list_d117f<BytecodeLabel, ZoneAllocator<BytecodeLabel>, ZoneAllocator<__list_node<BytecodeLabel>>>;

#[cfg(feature = "v8")]
pub type list_BFEntry_ZoneAllocator_BFEntry = __Cr_list_d117f<
    FilterGroupsCompileVisitor_BFEntry,
    ZoneAllocator<FilterGroupsCompileVisitor_BFEntry>,
    ZoneAllocator<__list_node<FilterGroupsCompileVisitor_BFEntry>>,
>;

#[cfg(feature = "v8")]
pub type list_Lookaround_ptr_fa1f =
    __Cr_list_d117f<*mut Lookaround, ZoneAllocator<*mut Lookaround>, ZoneAllocator<__list_node<*mut Lookaround>>>;

#[cfg(feature = "torque_base")]
pub type list_Block = __Cr_list_f801f<Block, allocator<Block>>;

#[cfg(feature = "v8")]
pub type list_EntryBuilder =
    __Cr_list_f801f<DebugSideTableBuilder_EntryBuilder, allocator<DebugSideTableBuilder_EntryBuilder>>;

#[cfg(feature = "unittests")]
pub type list_JumpTablePatcher = __Cr_list_f801f<JumpTablePatcher, allocator<JumpTablePatcher>>;

#[cfg(feature = "unittests")]
pub type list_JumpTableRunner = __Cr_list_f801f<JumpTableRunner, allocator<JumpTableRunner>>;

#[cfg(feature = "unittests")]
pub type list_ThreadWithNewIsolate = __Cr_list_f801f<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>;

impl<_Tp: Copy, _Alloc: Copy, T: Copy> __Cr_list_d117f<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> {
        __Cr___list_imp_3a807::<_Tp, _Alloc, T>::begin(this as *mut __Cr___list_imp_3a807<_Tp, _Alloc, T>)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __Cr___list_imp_3a807::<_Tp, _Alloc, T>::end(this as *mut __Cr___list_imp_3a807<_Tp, _Alloc, T>)
    }

    /// Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base<_Tp>,
        __l: *mut __list_node_base<_Tp>,
    ) {
        (*__l).__next_ = __Cr___list_imp_3a807::<_Tp, _Alloc, T>::__end_as_link(
            this as *const __Cr___list_imp_3a807<_Tp, _Alloc, T>,
        );
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

impl<_Tp: Copy, _Alloc: Copy> __Cr_list_f801f<_Tp, _Alloc> {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base<_Tp>,
        __l: *mut __list_node_base<_Tp>,
    ) {
        (*__l).__next_ =
            __Cr___list_imp_4eb0f::<_Tp, _Alloc>::__end_as_link(this as *const __Cr___list_imp_4eb0f<_Tp, _Alloc>);
        (*__f).__prev_ = (*this).base.__end_.__prev_;
        (*(*__f).__prev_).__next_ = __f;
        (*this).base.__end_.__prev_ = __l;
    }
}

#[cfg(feature = "v8")]
impl list_BFEntry_ZoneAllocator_BFEntry {
    pub unsafe fn emplace_back<T: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut FilterGroupsCompileVisitor_BFEntry {
        let node = __list_imp_BFEntry_ZoneAllocator_BFEntry::__create_node::<T>(
            this as *mut __list_imp_BFEntry_ZoneAllocator_BFEntry,
            /* prev = */ std::ptr::null_mut::<__list_node_base<FilterGroupsCompileVisitor_BFEntry>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<FilterGroupsCompileVisitor_BFEntry>>(),
            __args,
        );
        let nl = __list_node::<FilterGroupsCompileVisitor_BFEntry>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
        __list_node::<FilterGroupsCompileVisitor_BFEntry>::__get_value(node)
    }
}
