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

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::memory::{
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType, ConstructAt, __allocation_guard,
    __construct_at_ptr_ptr, __destroy_at, allocator, allocator_traits, default_delete, pointer_traits, shared_ptr,
    unique_ptr,
};
use crate::lib::tuple::tuple_4;
use crate::lib::type_traits::false_type;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::iterator::Dec;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::small_map::Inc;
use crate::src::handles::handles::New;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::maglev::maglev_known_node_aspects::Begin;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::lib::functional::ConstructTestBodyClosure_2;
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocationGuardThreadWithNewIsolate;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{NewIsolateScope, ThreadWithNewIsolate};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "v8")]
use crate::lib::memory::AllocationGuardBFEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalenceBracket;
#[cfg(feature = "v8")]
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
#[cfg(feature = "v8")]
use crate::src::heap::memory_measurement::MemoryMeasurementRequest;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_label::BytecodeLabel;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_compiler::BFEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Lookaround;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::EntryValue;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_func, __policy_storage};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::NewMove;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::PairTask;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::StrongRootAllocatorUsize;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneIntAllocator};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{Erase, Insert};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base<_Tp> {
    pub __prev: *mut __list_node_base<_Tp>,
    pub __next: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type ListNodeBaseElementOfImplCorpusType =
    __list_node_base<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_node_base<_Tp> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).__prev = Self::__self(this);
        (*this).__next = Self::__self(this);
    }

    #[inline]
    pub unsafe fn new(__prev: *mut Self, __next: *mut Self) -> Self {
        Self { __prev, __next, _of: std::marker::PhantomData }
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
    pub __value: _Tp,
}

pub type ListNodeElementOfImplCorpusType =
    __list_node<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_node<_Tp> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut _Tp { &raw mut (*this).__value }

    #[inline]
    pub unsafe fn new(__prev: *mut __list_node_base<_Tp>, __next: *mut __list_node_base<_Tp>) -> Self {
        Self { base: __list_node_base::<_Tp>::new(__prev, __next), __value: rt::room::<_Tp>() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn __as_link(this: *mut Self) -> *mut __list_node_base<_Tp> {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(this as *mut __list_node_base<_Tp>)
    }
}

impl __list_node<usize> {
    #[inline]
    pub unsafe fn new_list_node_base_ptr(
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
    ) -> Self {
        Self { base: __list_node_base::<usize>::new(__prev, __next), __value: 0 }
    }
}

impl<_Tp: Copy> New<*mut __list_node_base<_Tp>, *mut __list_node_base<_Tp>> for __list_node<_Tp> {
    #[inline(always)]
    unsafe fn new(__prev: *mut __list_node_base<_Tp>, __next: *mut __list_node_base<_Tp>) -> Self {
        __list_node::<_Tp>::new(__prev, __next)
    }
}

impl<_Tp: Copy> Destroy<(), (), (), 0, 0, 0> for __list_node<_Tp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __list_node::<_Tp>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator<_Tp> {
    pub __ptr: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type ListIteratorElementOfImplCorpusType =
    __list_iterator<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_iterator<_Tp> {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base<_Tp>) -> Self { Self { __ptr: __p, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn deref(self) -> *mut _Tp {
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node(self.__ptr))
    }

    #[inline]
    pub unsafe fn arrow(self) -> *mut _Tp {
        pointer_traits::<*mut _Tp>::pointer_to(__list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node(
            self.__ptr,
        )))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*(*this).__ptr).__next;
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*(*this).__ptr).__prev;
        this
    }
}

#[inline]
pub unsafe fn eq<_Tp: Copy>(__x: __list_iterator<_Tp>, __y: __list_iterator<_Tp>) -> bool { __x.__ptr == __y.__ptr }

#[inline]
pub unsafe fn ne<_Tp: Copy>(__x: __list_iterator<_Tp>, __y: __list_iterator<_Tp>) -> bool { !eq::<_Tp>(__x, __y) }

impl<_Tp: Copy> Inc for __list_iterator<_Tp> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __list_iterator::<_Tp>::inc(this) }
}

impl<_Tp: Copy> Dec for __list_iterator<_Tp> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __list_iterator::<_Tp>::dec(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator<_Tp> {
    pub __ptr: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type ListConstIteratorElementOfImplCorpusType =
    __list_const_iterator<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_const_iterator<_Tp> {
    #[inline]
    pub unsafe fn new(__p: *mut __list_node_base<_Tp>) -> Self { Self { __ptr: __p, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from___list_iterator(__p: __list_iterator<_Tp>) -> Self {
        Self { __ptr: __p.__ptr, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn deref(self) -> *const _Tp {
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node(self.__ptr))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*(*this).__ptr).__next;
        this
    }
}

#[inline]
pub unsafe fn eq_list_const_iterator<_Tp: Copy>(
    __x: __list_const_iterator<_Tp>,
    __y: __list_const_iterator<_Tp>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne_list_const_iterator<_Tp: Copy>(
    __x: __list_const_iterator<_Tp>,
    __y: __list_const_iterator<_Tp>,
) -> bool {
    !eq_list_const_iterator::<_Tp>(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp<_Tp, _Alloc> {
    pub __end: __list_node_base<_Tp>,
    pub __size: usize,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_2<_Tp, _Alloc, T> {
    pub __end: __list_node_base<_Tp>,
    pub __size: usize,
    pub __node_alloc: T,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type ListImpI32 = __list_imp_2<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type ListImpZoneIntAllocator = __list_imp_2<i32, ZoneIntAllocator, ZoneAllocator<__list_node<i32>>>;

pub type ListImpI8 = __list_imp<pair<i8, *const i8>, allocator<pair<i8, *const i8>>>;

#[cfg(feature = "v8")]
pub type ListImpAsyncStackTrace = __list_imp<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

pub type ListImpElementOfImplCorpusType = __list_imp<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type ListImpBasicBlockProfilerData = __list_imp<
    unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>,
    allocator<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>,
>;

pub type ListImpU16 = __list_imp<vector<u16, allocator<u16>>, allocator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type ListImpU32 = __list_imp_2<u32, ZoneAllocator<u32>, ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type ListImpControlEquivalenceBracket = __list_imp_2<
    ControlEquivalenceBracket,
    ZoneAllocator<ControlEquivalenceBracket>,
    ZoneAllocator<__list_node<ControlEquivalenceBracket>>,
>;

#[cfg(feature = "v8")]
pub type ListImpBytecodeLabel =
    __list_imp_2<BytecodeLabel, ZoneAllocator<BytecodeLabel>, ZoneAllocator<__list_node<BytecodeLabel>>>;

#[cfg(feature = "v8")]
pub type ListImpBFEntry = __list_imp_2<BFEntry, ZoneAllocator<BFEntry>, ZoneAllocator<__list_node<BFEntry>>>;

#[cfg(feature = "v8")]
pub type ListImpLookaround =
    __list_imp_2<*mut Lookaround, ZoneAllocator<*mut Lookaround>, ZoneAllocator<__list_node<*mut Lookaround>>>;

impl<_Tp: Copy, _Alloc: Copy> __list_imp<_Tp, _Alloc> {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base<_Tp> {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(&raw const (*this).__end as *mut __list_node_base<_Tp>)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size == 0 }

    /// Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base<_Tp>, __l: *mut __list_node_base<_Tp>) {
        (*(*__f).__prev).__next = (*__l).__next;
        (*(*__l).__next).__prev = (*__f).__prev;
    }
}

impl<_Tp: Copy, _Alloc: Copy, T: Copy> __list_imp_2<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn __end_as_link(this: *const Self) -> *mut __list_node_base<_Tp> {
        pointer_traits::<*mut __list_node_base<_Tp>>::pointer_to(&raw const (*this).__end as *mut __list_node_base<_Tp>)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> { __list_iterator::<_Tp>::new((*this).__end.__next) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __list_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __unlink_nodes(__f: *mut __list_node_base<_Tp>, __l: *mut __list_node_base<_Tp>) {
        (*(*__f).__prev).__next = (*__l).__next;
        (*(*__l).__next).__prev = (*__f).__prev;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: _Alloc)
    where
        T: container_memory::New<_Alloc, _Tp>,
    {
        __list_node_base::<_Tp>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
        (*this).__node_alloc = <T as container_memory::New<_Alloc, _Tp>>::new(__a);
    }

    pub unsafe fn destroy_2(this: *mut Self)
    where
        Self: DeleteNodeI32<_Tp>,
    {
        Self::clear_2(this);
    }

    pub unsafe fn clear_2(this: *mut Self)
    where
        Self: DeleteNodeI32<_Tp>,
    {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<_Tp>::__as_node(f);
                f = (*f).__next;
                <Self as DeleteNodeI32<_Tp>>::__delete_node(this, np);
            }
        }
    }
}

impl<_Tp: Copy> __list_imp<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __list_iterator<_Tp> {
        __list_iterator::<_Tp>::new((*this).__end.__next)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_const_iterator::<_Tp>::new((*this).__end.__next)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __list_iterator<_Tp> {
        __list_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_const_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_with_true_type(this, __c, rt::zeroed!(false_type));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __create_node<T: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_allocator(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<__list_node<_Tp>, *mut __list_node_base<_Tp>, *mut __list_node_base<_Tp>>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct::<_Tp, T, (), false, (), (), false>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            __args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __create_node_3(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *const _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_allocator(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __list_node<_Tp> as ConstructAt<
            *mut __list_node_base<_Tp>,
            *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
        >>::__construct_at(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_3::<allocator<__list_node<_Tp>>, _Tp>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            *__args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn __create_node_move(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_allocator(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __list_node<_Tp> as ConstructAt<
            *mut __list_node_base<_Tp>,
            *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
        >>::__construct_at(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_3::<allocator<__list_node<_Tp>>, _Tp>(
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
    pub unsafe fn __create_node_tuple(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *const _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_allocator(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<__list_node<_Tp>, *mut __list_node_base<_Tp>, *mut __list_node_base<_Tp>>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_6::<allocator<__list_node<_Tp>>, _Tp>(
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
    pub unsafe fn __create_node_tuple_move(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut _Tp,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_allocator(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<__list_node<_Tp>, *mut __list_node_base<_Tp>, *mut __list_node_base<_Tp>>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_4::<allocator<__list_node<_Tp>>, _Tp>(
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
    pub unsafe fn __create_node_2<T: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        _Tp: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_allocator(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<__list_node<_Tp>, *mut __list_node_base<_Tp>, *mut __list_node_base<_Tp>>(
            __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_5::<allocator<__list_node<_Tp>>, _Tp, T, 0>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            __args,
        );
        __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<_Tp>>>::destroy::<_Tp, (), (), 0>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(__node),
        );
        __destroy_at::<__list_node<_Tp>, (), (), 0>(__node);
        allocator_traits::<allocator<__list_node<_Tp>>>::deallocate::<__list_node<_Tp>>(
            &raw mut (*this).__end as *mut allocator<__list_node<_Tp>>,
            __node,
            1,
        );
    }

    #[inline]
    pub unsafe fn __delete_node_list_node_ptr(this: *mut Self, __node: *mut __list_node<_Tp>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<_Tp>>>::deallocate::<__list_node<_Tp>>(
            &raw mut (*this).__end as *mut allocator<__list_node<_Tp>>,
            __node,
            1,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(this: *mut Self, __c: *mut Self, p2: false_type) {}

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __list_node_base::<_Tp>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
    }

    #[inline]
    pub unsafe fn construct_from___list_node(this: *mut Self, __a: allocator<__list_node<_Tp>>) {
        __list_node_base::<_Tp>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
    }

    pub unsafe fn destroy(this: *mut Self)
    where
        Self: DeleteNode<_Tp>,
    {
        Self::clear(this);
    }

    pub unsafe fn destroy_2(this: *mut Self) { Self::clear_2(this); }

    pub unsafe fn clear(this: *mut Self)
    where
        Self: DeleteNode<_Tp>,
    {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<_Tp>::__as_node(f);
                f = (*f).__next;
                <Self as DeleteNode<_Tp>>::__delete_node(this, np);
            }
        }
    }

    pub unsafe fn clear_2(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<_Tp>::__as_node(f);
                f = (*f).__next;
                Self::__delete_node_list_node_ptr(this, np);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
    #[inline]
    pub unsafe fn __create_node_2(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *const _Tp,
    ) -> *mut __list_node<_Tp>
    where
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        rt::local!(
            guard = __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::construct(
                (*this).__node_alloc,
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __list_node<_Tp> as ConstructAt<
            *mut __list_node_base<_Tp>,
            *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
        >>::__construct_at(
            __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<_Tp>>>::construct_ref_3::<*mut ZoneAllocator<__list_node<_Tp>>, _Tp>(
            &raw mut (*this).__node_alloc,
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            *__args,
        );
        __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut _Tp,
    ) -> *mut __list_node<_Tp>
    where
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        rt::local!(
            guard = __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::construct(
                (*this).__node_alloc,
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __list_node<_Tp> as ConstructAt<
            *mut __list_node_base<_Tp>,
            *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
            *mut *mut __list_node_base<_Tp>,
        >>::__construct_at(
            __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<_Tp>>>::construct_ref_3::<*mut ZoneAllocator<__list_node<_Tp>>, _Tp>(
            &raw mut (*this).__node_alloc,
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            *__args,
        );
        __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::__release_ptr(guard)
    }

    pub unsafe fn destroy(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            f = l;
        }
    }
}

#[cfg(feature = "v8")]
impl ListImpBFEntry {
    #[inline]
    pub unsafe fn __create_node_ptr<T: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<BFEntry>,
        __next: *mut __list_node_base<BFEntry>,
        __args: *mut *mut T,
    ) -> *mut __list_node<BFEntry> {
        rt::local!(guard = AllocationGuardBFEntry::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<__list_node<BFEntry>, *mut __list_node_base<BFEntry>, *mut __list_node_base<BFEntry>>(
            AllocationGuardBFEntry::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<BFEntry>>>::construct::<T>(
            &raw mut (*this).__node_alloc,
            __list_node::<BFEntry>::__get_value(AllocationGuardBFEntry::__get(guard)),
            *__args,
        );
        AllocationGuardBFEntry::__release_ptr(guard)
    }
}

#[cfg(feature = "unittests")]
impl __list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> {
    #[inline]
    pub unsafe fn __create_node_test_body_closure<_Args0: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<ThreadWithNewIsolate>,
        __next: *mut __list_node_base<ThreadWithNewIsolate>,
        __args: *mut _Args0,
    ) -> *mut __list_node<ThreadWithNewIsolate>
    where
        _Args0: rt::Destroy + NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: ConstructTestBodyClosure_2<_Args0>,
    {
        rt::object!(
            guard = AllocationGuardThreadWithNewIsolate::construct_allocator(
                allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<
            __list_node<ThreadWithNewIsolate>,
            *mut __list_node_base<ThreadWithNewIsolate>,
            *mut __list_node_base<ThreadWithNewIsolate>,
        >(AllocationGuardThreadWithNewIsolate::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<ThreadWithNewIsolate>>>::construct_test_body_closure::<_Args0>(
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<ThreadWithNewIsolate>::__get_value(AllocationGuardThreadWithNewIsolate::__get(guard)),
            __args,
        );
        AllocationGuardThreadWithNewIsolate::__release_ptr(guard)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<CopyableAny, T, U> for __list_imp<CopyableAny, allocator<CopyableAny>>
where
    CopyableAny: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<CopyableAny>,
        __next: *mut __list_node_base<CopyableAny>,
        __args: T,
    ) -> *mut __list_node<CopyableAny> {
        __list_imp::<CopyableAny, allocator<CopyableAny>>::__create_node::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ListImpAsyncStackTrace as CreateNode<shared_ptr<AsyncStackTrace>, *mut shared_ptr<AsyncStackTrace>, shared_ptr<AsyncStackTrace>>: __create_node(this: *mut Self, __prev: *mut __list_node_base<shared_ptr<AsyncStackTrace>>, __next: *mut __list_node_base<shared_ptr<AsyncStackTrace>>, __args: *mut shared_ptr<AsyncStackTrace>) -> *mut __list_node<shared_ptr<AsyncStackTrace>> = Self::__create_node::<*mut shared_ptr<AsyncStackTrace>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<TupleStringBasicStringCopyableAny, T, U>
    for __list_imp<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>
where
    TupleStringBasicStringCopyableAny: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleStringBasicStringCopyableAny>,
        __next: *mut __list_node_base<TupleStringBasicStringCopyableAny>,
        __args: T,
    ) -> *mut __list_node<TupleStringBasicStringCopyableAny> {
        __list_imp::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::__create_node::<T>(
            this, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(ListImpBasicBlockProfilerData as CreateNode<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>, *mut unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>, unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>: __create_node(this: *mut Self, __prev: *mut __list_node_base<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>, __next: *mut __list_node_base<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>, __args: *mut unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>) -> *mut __list_node<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>> = Self::__create_node::<*mut unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>);
#[cfg(feature = "testing")]
rt::forward!(ListImpU16 as CreateNode<vector<u16, allocator<u16>>, *mut vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>: __create_node(this: *mut Self, __prev: *mut __list_node_base<vector<u16, allocator<u16>>>, __next: *mut __list_node_base<vector<u16, allocator<u16>>>, __args: *mut vector<u16, allocator<u16>>) -> *mut __list_node<vector<u16, allocator<u16>>> = Self::__create_node::<*mut vector<u16, allocator<u16>>>);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>> as CreateNode<MemoryMeasurementRequest, *mut MemoryMeasurementRequest, MemoryMeasurementRequest>: __create_node(this: *mut Self, __prev: *mut __list_node_base<MemoryMeasurementRequest>, __next: *mut __list_node_base<MemoryMeasurementRequest>, __args: *mut MemoryMeasurementRequest) -> *mut __list_node<MemoryMeasurementRequest> = Self::__create_node::<*mut MemoryMeasurementRequest>);
#[cfg(feature = "unittests")]
rt::forward!(ListImpI32 as CreateNodeI32<i32, *const i32>: __create_node(this: *mut Self, __prev: *mut __list_node_base<i32>, __next: *mut __list_node_base<i32>, __args: *const i32) -> *mut __list_node<i32> = Self::__create_node);
#[cfg(feature = "unittests")]
rt::forward!(ListImpZoneIntAllocator as CreateNodeI32<i32, *const i32>: __create_node(this: *mut Self, __prev: *mut __list_node_base<i32>, __next: *mut __list_node_base<i32>, __args: *const i32) -> *mut __list_node<i32> = Self::__create_node_2);
#[cfg(feature = "v8")]
rt::forward!(ListImpLookaround as CreateNodeI32<*mut Lookaround, *const *mut Lookaround>: __create_node(this: *mut Self, __prev: *mut __list_node_base<*mut Lookaround>, __next: *mut __list_node_base<*mut Lookaround>, __args: *const *mut Lookaround) -> *mut __list_node<*mut Lookaround> = Self::__create_node_2);
#[cfg(feature = "unittests")]
rt::forward!(ListImpElementOfImplCorpusType as CreateNode<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: __create_node(this: *mut Self, __prev: *mut ListNodeBaseElementOfImplCorpusType, __next: *mut ListNodeBaseElementOfImplCorpusType, __args: *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>) -> *mut ListNodeElementOfImplCorpusType = Self::__create_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as CreateNode<TupleElementOfImplCorpusTypeVariant, *const TupleElementOfImplCorpusTypeVariant, *const TupleElementOfImplCorpusTypeVariant>: __create_node(this: *mut Self, __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeVariant>, __next: *mut __list_node_base<TupleElementOfImplCorpusTypeVariant>, __args: *const TupleElementOfImplCorpusTypeVariant) -> *mut __list_node<TupleElementOfImplCorpusTypeVariant> = Self::__create_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as CreateNode<TupleElementOfImplCorpusTypeVariantVariant, *const TupleElementOfImplCorpusTypeVariantVariant, *const TupleElementOfImplCorpusTypeVariantVariant>: __create_node(this: *mut Self, __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeVariantVariant>, __next: *mut __list_node_base<TupleElementOfImplCorpusTypeVariantVariant>, __args: *const TupleElementOfImplCorpusTypeVariantVariant) -> *mut __list_node<TupleElementOfImplCorpusTypeVariantVariant> = Self::__create_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(ListImpElementOfImplCorpusType as CreateNode<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: __create_node(this: *mut Self, __prev: *mut ListNodeBaseElementOfImplCorpusType, __next: *mut ListNodeBaseElementOfImplCorpusType, __args: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>) -> *mut ListNodeElementOfImplCorpusType = Self::__create_node_tuple_move);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as CreateNode<TupleElementOfImplCorpusTypeVariant, *mut TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariant>: __create_node(this: *mut Self, __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeVariant>, __next: *mut __list_node_base<TupleElementOfImplCorpusTypeVariant>, __args: *mut TupleElementOfImplCorpusTypeVariant) -> *mut __list_node<TupleElementOfImplCorpusTypeVariant> = Self::__create_node_tuple_move);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as CreateNode<TupleElementOfImplCorpusTypeVariantVariant, *mut TupleElementOfImplCorpusTypeVariantVariant, TupleElementOfImplCorpusTypeVariantVariant>: __create_node(this: *mut Self, __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeVariantVariant>, __next: *mut __list_node_base<TupleElementOfImplCorpusTypeVariantVariant>, __args: *mut TupleElementOfImplCorpusTypeVariantVariant) -> *mut __list_node<TupleElementOfImplCorpusTypeVariantVariant> = Self::__create_node_tuple_move);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<TupleU8ListU8, T, U> for __list_imp<TupleU8ListU8, allocator<TupleU8ListU8>>
where
    TupleU8ListU8: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleU8ListU8>,
        __next: *mut __list_node_base<TupleU8ListU8>,
        __args: T,
    ) -> *mut __list_node<TupleU8ListU8> {
        __list_imp::<TupleU8ListU8, allocator<TupleU8ListU8>>::__create_node_2::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<TupleElementOfImplCorpusTypeVariantList, T, U>
    for __list_imp<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>
where
    TupleElementOfImplCorpusTypeVariantList: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeVariantList>,
        __next: *mut __list_node_base<TupleElementOfImplCorpusTypeVariantList>,
        __args: T,
    ) -> *mut __list_node<TupleElementOfImplCorpusTypeVariantList> {
        __list_imp::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__create_node_2::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<VariantVariant, T, U> for __list_imp<VariantVariant, allocator<VariantVariant>>
where
    VariantVariant: ConstructMove<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<VariantVariant>,
        __next: *mut __list_node_base<VariantVariant>,
        __args: T,
    ) -> *mut __list_node<VariantVariant> {
        __list_imp::<VariantVariant, allocator<VariantVariant>>::__create_node_2::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ListImpU32 as CreateNodeBfEntry<u32, u32, u32>: __create_node(this: *mut Self, __prev: *mut __list_node_base<u32>, __next: *mut __list_node_base<u32>, __args: *mut u32) -> *mut __list_node<u32> = Self::__create_node);
#[cfg(feature = "v8")]
rt::forward!(ListImpBytecodeLabel as CreateNodeBfEntry<BytecodeLabel, BytecodeLabel, BytecodeLabel>: __create_node(this: *mut Self, __prev: *mut __list_node_base<BytecodeLabel>, __next: *mut __list_node_base<BytecodeLabel>, __args: *mut BytecodeLabel) -> *mut __list_node<BytecodeLabel> = Self::__create_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<usize, StrongRootAllocatorUsize> as CreateNode<usize, *mut usize, usize>: __create_node(this: *mut Self, __prev: *mut __list_node_base<usize>, __next: *mut __list_node_base<usize>, __args: *mut usize) -> *mut __list_node<usize> = __list_imp::<usize, StrongRootAllocatorUsize>::__create_node);
#[cfg(feature = "v8")]
rt::forward!(ListImpControlEquivalenceBracket as CreateNodeI32<ControlEquivalenceBracket, *const ControlEquivalenceBracket>: __create_node(this: *mut Self, __prev: *mut __list_node_base<ControlEquivalenceBracket>, __next: *mut __list_node_base<ControlEquivalenceBracket>, __args: *const ControlEquivalenceBracket) -> *mut __list_node<ControlEquivalenceBracket> = Self::__create_node_control_equivalence_bracket);

#[cfg(feature = "v8")]
impl<T: Copy> CreateNodeBfEntry<BFEntry, *mut T, *mut *mut T> for ListImpBFEntry {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<BFEntry>,
        __next: *mut __list_node_base<BFEntry>,
        __args: *mut *mut T,
    ) -> *mut __list_node<BFEntry> {
        ListImpBFEntry::__create_node_ptr::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__list_imp<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>> as CreateNodeEntryBuilder<DebugSideTableBuilderEntryBuilder, *const i32, i32, vector<EntryValue, allocator<EntryValue>>, *const i32, vector<EntryValue, allocator<EntryValue>>>: __create_node(this: *mut Self, __prev: *mut __list_node_base<DebugSideTableBuilderEntryBuilder>, __next: *mut __list_node_base<DebugSideTableBuilderEntryBuilder>, __args: *const i32, __args_2: *mut i32, __args_3: *mut vector<EntryValue, allocator<EntryValue>>) -> *mut __list_node<DebugSideTableBuilderEntryBuilder> = __list_imp::<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>::__create_node_entry_builder);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<JumpTableRunner, allocator<JumpTableRunner>> as CreateNodeEntryBuilder<JumpTableRunner, *mut *mut Isolate, usize, i32, *mut Isolate, *mut i32>: __create_node(this: *mut Self, __prev: *mut __list_node_base<JumpTableRunner>, __next: *mut __list_node_base<JumpTableRunner>, __args: *mut *mut Isolate, __args_2: *mut usize, __args_3: *mut i32) -> *mut __list_node<JumpTableRunner> = __list_imp::<JumpTableRunner, allocator<JumpTableRunner>>::__create_node_jump_table_runner);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<CopyableAny, allocator<CopyableAny>> as DeleteNode<CopyableAny>: __delete_node(this: *mut Self, __node: *mut __list_node<CopyableAny>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(ListImpAsyncStackTrace as DeleteNode<shared_ptr<AsyncStackTrace>>: __delete_node(this: *mut Self, __node: *mut __list_node<shared_ptr<AsyncStackTrace>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleU8ListU8, allocator<TupleU8ListU8>> as DeleteNode<TupleU8ListU8>: __delete_node(this: *mut Self, __node: *mut __list_node<TupleU8ListU8>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> as DeleteNode<TupleStringBasicStringCopyableAny>: __delete_node(this: *mut Self, __node: *mut __list_node<TupleStringBasicStringCopyableAny>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<VariantVariant, allocator<VariantVariant>> as DeleteNode<VariantVariant>: __delete_node(this: *mut Self, __node: *mut __list_node<VariantVariant>) = Self::__delete_node);
rt::forward!(ListImpU16 as DeleteNode<vector<u16, allocator<u16>>>: __delete_node(this: *mut Self, __node: *mut __list_node<vector<u16, allocator<u16>>>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>> as DeleteNode<MemoryMeasurementRequest>: __delete_node(this: *mut Self, __node: *mut __list_node<MemoryMeasurementRequest>) = Self::__delete_node);
#[cfg(feature = "builtins")]
rt::forward!(__list_imp<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> as DeleteNode<CodeAssemblerLabel>: __delete_node(this: *mut Self, __node: *mut __list_node<CodeAssemblerLabel>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>> as DeleteNode<DebugSideTableBuilderEntryBuilder>: __delete_node(this: *mut Self, __node: *mut __list_node<DebugSideTableBuilderEntryBuilder>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<JumpTablePatcher, allocator<JumpTablePatcher>> as DeleteNode<JumpTablePatcher>: __delete_node(this: *mut Self, __node: *mut __list_node<JumpTablePatcher>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<JumpTableRunner, allocator<JumpTableRunner>> as DeleteNode<JumpTableRunner>: __delete_node(this: *mut Self, __node: *mut __list_node<JumpTableRunner>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> as DeleteNode<ThreadWithNewIsolate>: __delete_node(this: *mut Self, __node: *mut __list_node<ThreadWithNewIsolate>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(ListImpI32 as DeleteNodeI32<i32>: __delete_node(this: *mut Self, __node: *mut __list_node<i32>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<PairTask, allocator<PairTask>> as DeleteNode<PairTask>: __delete_node(this: *mut Self, __node: *mut __list_node<PairTask>) = __list_imp::<PairTask, allocator<PairTask>>::__delete_node_task);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> as DeleteNode<TupleElementOfImplCorpusTypeVariantList>: __delete_node(this: *mut Self, __node: *mut __list_node<TupleElementOfImplCorpusTypeVariantList>) = __list_imp::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__delete_node_tuple);
#[cfg(feature = "v8")]
rt::forward!(ListImpBFEntry as DeleteNodeI32<BFEntry>: __delete_node(this: *mut Self, __node: *mut __list_node<BFEntry>) = Self::__delete_node);

pub trait DeleteNode<_Tp>: Sized {
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>);
}

pub trait DeleteNodeI32<_Tp>: Sized {
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list<_Tp, _Alloc> {
    pub base: __list_imp<_Tp, _Alloc>,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

impl<_Tp: Copy> list<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp>,
    {
        __list_imp::<_Tp, allocator<_Tp>>::destroy(this as *mut __list_imp<_Tp, allocator<_Tp>>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __list_imp::<_Tp, allocator<_Tp>>::destroy_2(this as *mut __list_imp<_Tp, allocator<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __list_imp::<_Tp, allocator<_Tp>>::construct(this as *mut __list_imp<_Tp, allocator<_Tp>>);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp::<_Tp, allocator<_Tp>>::empty(this as *const __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __list_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::begin_mut(this as *mut __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::begin(this as *const __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __list_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::end_mut(this as *mut __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::end(this as *const __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn front_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end.__next))
    }

    #[inline]
    pub unsafe fn back_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end.__prev))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp>,
    {
        __list_imp::<_Tp, allocator<_Tp>>::clear(this as *mut __list_imp<_Tp, allocator<_Tp>>);
    }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base<_Tp>,
        __f: *mut __list_node_base<_Tp>,
        __l: *mut __list_node_base<_Tp>,
    ) {
        (*(*__p).__prev).__next = __f;
        (*__f).__prev = (*__p).__prev;
        (*__p).__prev = __l;
        (*__l).__next = __p;
    }

    pub unsafe fn construct_copy(this: *mut Self, __c: *const Self)
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, *const _Tp, *const _Tp>,
    {
        __list_imp::<_Tp, allocator<_Tp>>::construct_from___list_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            allocator_traits::<allocator<__list_node<_Tp>>>::select_on_container_copy_construction(allocator::<
                __list_node<_Tp>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin(__c);
        let e = Self::end(__c);
        while ne_list_const_iterator::<_Tp>(i, e) {
            Self::push_back_copy_2(this, i.deref());
            __list_const_iterator::<_Tp>::inc(&raw mut i);
        }
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn construct_copy_2(this: *mut Self, __c: *const Self)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        __list_imp::<_Tp, allocator<_Tp>>::construct_from___list_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            allocator_traits::<allocator<__list_node<_Tp>>>::select_on_container_copy_construction(allocator::<
                __list_node<_Tp>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin(__c);
        let e = Self::end(__c);
        while ne_list_const_iterator::<_Tp>(i, e) {
            Self::push_back_copy(this, i.deref());
            __list_const_iterator::<_Tp>::inc(&raw mut i);
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __c: *mut Self) {
        __list_imp::<_Tp, allocator<_Tp>>::construct_from___list_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            *(&raw mut (*__c).base.__end as *mut allocator<__list_node<_Tp>>),
        );
        Self::splice(this, __list_const_iterator::<_Tp>::from___list_iterator(Self::end_mut(this)), __c);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __c: *mut Self) -> *mut Self
    where
        Self: Clear,
    {
        Self::__move_assign(this, __c, rt::zeroed!(false_type));
        this
    }

    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: false_type)
    where
        Self: Clear,
    {
        <Self as Clear>::clear(this);
        __list_imp::<_Tp, allocator<_Tp>>::__move_assign_alloc(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            __c as *mut __list_imp<_Tp, allocator<_Tp>>,
        );
        Self::splice(this, __list_const_iterator::<_Tp>::from___list_iterator(Self::end_mut(this)), __c);
    }

    pub unsafe fn push_back_copy_2(this: *mut Self, __x: *const _Tp)
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, *const _Tp, *const _Tp>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNode<_Tp, *const _Tp, *const _Tp>>::__create_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    #[cfg(feature = "builtins")]
    pub unsafe fn push_back_copy(this: *mut Self, __x: *const _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        let node = __list_imp::<_Tp, allocator<_Tp>>::__create_node_3(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    #[cfg(feature = "testing")]
    pub unsafe fn push_back_2(this: *mut Self, __x: *mut _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        let node = __list_imp::<_Tp, allocator<_Tp>>::__create_node_move(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn emplace_back<T: Copy, _Args1: Copy, U: Copy, _Args0: Copy, _Args2: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: *mut _Args1,
        __args_3: *mut U,
    ) -> *mut _Tp
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNodeEntryBuilder<_Tp, T, _Args1, U, _Args0, _Args2>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNodeEntryBuilder<_Tp, T, _Args1, U, _Args0, _Args2>>::__create_node(this as *mut __list_imp<_Tp, allocator<_Tp>>, /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(), /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(), __args, __args_2, __args_3);
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<_Tp>::__get_value(node)
    }

    pub unsafe fn insert(this: *mut Self, __p: __list_const_iterator<_Tp>, __x: *mut _Tp) -> __list_iterator<_Tp>
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, *mut _Tp, _Tp>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNode<_Tp, *mut _Tp, _Tp>>::__create_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes(__p.__ptr, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_iterator::new(nl)
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn insert_2(this: *mut Self, __p: __list_const_iterator<_Tp>, __x: *mut _Tp) -> __list_iterator<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        *mut __list_node<_Tp>: ConstructAt<
                *mut __list_node_base<_Tp>,
                *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
                *mut *mut __list_node_base<_Tp>,
            >,
    {
        let node = __list_imp::<_Tp, allocator<_Tp>>::__create_node_move(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes(__p.__ptr, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_iterator::new(nl)
    }

    pub unsafe fn pop_front(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end.__next;
        __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        __list_imp::<_Tp, allocator<_Tp>>::__delete_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            __list_node_base::<_Tp>::__as_node(n),
        );
    }

    pub unsafe fn erase_2(this: *mut Self, __p: __list_const_iterator<_Tp>) -> __list_iterator<_Tp>
    where
        __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp>,
    {
        rt::check!(ne_list_const_iterator::<_Tp>(__p, __list_const_iterator::<_Tp>::from___list_iterator(Self::end_mut(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr;
        let r = (*n).__next;
        __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        <__list_imp<_Tp, allocator<_Tp>> as DeleteNode<_Tp>>::__delete_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            __list_node_base::<_Tp>::__as_node(n),
        );
        __list_iterator::new(r)
    }

    pub unsafe fn erase(this: *mut Self, __p: __list_const_iterator<_Tp>) -> __list_iterator<_Tp> {
        rt::check!(ne_list_const_iterator::<_Tp>(__p, __list_const_iterator::<_Tp>::from___list_iterator(Self::end_mut(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr;
        let r = (*n).__next;
        __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        __list_imp::<_Tp, allocator<_Tp>>::__delete_node_list_node_ptr(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            __list_node_base::<_Tp>::__as_node(n),
        );
        __list_iterator::new(r)
    }

    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator<_Tp>, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end.__next;
            let l = (*__c).base.__end.__prev;
            __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr, f, l);
            (*this).base.__size = (*this).base.__size.wrapping_add((*__c).base.__size);
            (*__c).base.__size = 0;
        }
    }

    pub unsafe fn splice_with_i(
        this: *mut Self,
        __p: __list_const_iterator<_Tp>,
        __c: *mut Self,
        __i: __list_const_iterator<_Tp>,
    ) {
        if __p.__ptr != __i.__ptr && __p.__ptr != (*__i.__ptr).__next {
            let f = __i.__ptr;
            __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(f, f);
            Self::__link_nodes(__p.__ptr, f, f);
            (*__c).base.__size = (*__c).base.__size.wrapping_sub(1);
            (*this).base.__size = (*this).base.__size.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_2<_Tp, _Alloc, T> {
    pub base: __list_imp_2<_Tp, _Alloc, T>,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type ListI32 = list_2<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

impl<_Tp: Copy, _Alloc: Copy, T: Copy> list_2<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __list_imp_2<_Tp, _Alloc, T>: DeleteNodeI32<_Tp>,
    {
        __list_imp_2::<_Tp, _Alloc, T>::destroy_2(this as *mut __list_imp_2<_Tp, _Alloc, T>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: _Alloc)
    where
        T: container_memory::New<_Alloc, _Tp>,
    {
        __list_imp_2::<_Tp, _Alloc, T>::construct(this as *mut __list_imp_2<_Tp, _Alloc, T>, __a);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> {
        __list_imp_2::<_Tp, _Alloc, T>::begin(this as *mut __list_imp_2<_Tp, _Alloc, T>)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __list_imp_2::<_Tp, _Alloc, T>::end(this as *mut __list_imp_2<_Tp, _Alloc, T>)
    }

    /// Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base<_Tp>,
        __l: *mut __list_node_base<_Tp>,
    ) {
        (*__l).__next = __list_imp_2::<_Tp, _Alloc, T>::__end_as_link(this as *const __list_imp_2<_Tp, _Alloc, T>);
        (*__f).__prev = (*this).base.__end.__prev;
        (*(*__f).__prev).__next = __f;
        (*this).base.__end.__prev = __l;
    }

    pub unsafe fn push_back(this: *mut Self, __x: *const _Tp)
    where
        __list_imp_2<_Tp, _Alloc, T>: CreateNodeI32<_Tp, *const _Tp>,
    {
        let node = <__list_imp_2<_Tp, _Alloc, T> as CreateNodeI32<_Tp, *const _Tp>>::__create_node(
            this as *mut __list_imp_2<_Tp, _Alloc, T>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub type ListZoneIntAllocator = list_2<i32, ZoneIntAllocator, ZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "v8")]
impl<_Tp: Copy> list_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __list_imp_2::<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>::destroy(
            this as *mut __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __list_imp_2::<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>::empty(
            this as *const __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>,
        )
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end.__next))
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<_Tp>::__get_value(__list_node_base::<_Tp>::__as_node((*this).base.__end.__prev))
    }

    pub unsafe fn emplace_back<T: Copy, _Args0: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>: CreateNodeBfEntry<_Tp, T, _Args0>,
    {
        let node = <__list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> as CreateNodeBfEntry<
            _Tp,
            T,
            _Args0,
        >>::__create_node(
            this as *mut __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __args,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<_Tp>::__get_value(node)
    }
}

pub type ListI8 = list<pair<i8, *const i8>, allocator<pair<i8, *const i8>>>;

#[cfg(feature = "v8")]
pub type ListAsyncStackTrace = list<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

pub type ListElementOfImplCorpusType = list<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type ListBasicBlockProfilerData = list<
    unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>,
    allocator<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>,
>;

pub type ListU16 = list<vector<u16, allocator<u16>>, allocator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type ListU32 = list_2<u32, ZoneAllocator<u32>, ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type ListControlEquivalenceBracket = list_2<
    ControlEquivalenceBracket,
    ZoneAllocator<ControlEquivalenceBracket>,
    ZoneAllocator<__list_node<ControlEquivalenceBracket>>,
>;

#[cfg(feature = "v8")]
pub type ListBytecodeLabel =
    list_2<BytecodeLabel, ZoneAllocator<BytecodeLabel>, ZoneAllocator<__list_node<BytecodeLabel>>>;

#[cfg(feature = "v8")]
pub type ListBFEntry = list_2<BFEntry, ZoneAllocator<BFEntry>, ZoneAllocator<__list_node<BFEntry>>>;

#[cfg(feature = "v8")]
pub type ListLookaround =
    list_2<*mut Lookaround, ZoneAllocator<*mut Lookaround>, ZoneAllocator<__list_node<*mut Lookaround>>>;

impl<_Tp: Copy> Destroy<(), (), (), 0, 0, 0> for list<_Tp, allocator<_Tp>>
where
    __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { list::<_Tp, allocator<_Tp>>::destroy_2(this) }
}

impl<_Tp: Copy> Construct for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { list::<_Tp, allocator<_Tp>>::construct(this) }
}

impl<_Tp: Copy> Size for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { list::<_Tp, allocator<_Tp>>::size(this) }
}

impl<_Tp: Copy> Begin<*mut list<_Tp, allocator<_Tp>>, __list_iterator<_Tp>> for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> { list::<_Tp, allocator<_Tp>>::begin_mut(this) }
}

#[cfg(feature = "v8")]
rt::forward!(ListAsyncStackTrace as Clear: clear(this: *mut Self) = Self::clear);
#[cfg(feature = "v8")]
rt::forward!(list<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>> as Clear: clear(this: *mut Self) = Self::clear);
#[cfg(feature = "torque_base")]
rt::forward!(list<Block, allocator<Block>> as Clear: clear(this: *mut Self) = list::<Block, allocator<Block>>::clear_block);

impl<_Tp: Copy, _Alloc: Copy> list<_Tp, _Alloc> {
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base<_Tp>,
        __l: *mut __list_node_base<_Tp>,
    ) {
        (*__l).__next = __list_imp::<_Tp, _Alloc>::__end_as_link(this as *const __list_imp<_Tp, _Alloc>);
        (*__f).__prev = (*this).base.__end.__prev;
        (*(*__f).__prev).__next = __f;
        (*this).base.__end.__prev = __l;
    }

    pub unsafe fn push_back(this: *mut Self, __x: *mut _Tp)
    where
        __list_imp<_Tp, _Alloc>: CreateNode<_Tp, *mut _Tp, _Tp>,
    {
        let node = <__list_imp<_Tp, _Alloc> as CreateNode<_Tp, *mut _Tp, _Tp>>::__create_node(
            this as *mut __list_imp<_Tp, _Alloc>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __x,
        );
        let nl = __list_node::<_Tp>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(list<CopyableAny, allocator<CopyableAny>> as ConstructMove<*const list<CopyableAny, allocator<CopyableAny>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(ListElementOfImplCorpusType as ConstructMove<*const ListElementOfImplCorpusType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleU8ListU8, allocator<TupleU8ListU8>> as ConstructMove<*const list<TupleU8ListU8, allocator<TupleU8ListU8>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> as ConstructMove<*const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as ConstructMove<*const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> as ConstructMove<*const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as ConstructMove<*const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<VariantVariant, allocator<VariantVariant>> as ConstructMove<*const list<VariantVariant, allocator<VariantVariant>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(list<ElementOfImplCorpusType, allocator<usize>> as ConstructMove<*const list<ElementOfImplCorpusType, allocator<usize>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(list<i32, allocator<i32>> as ConstructMove<*const list<i32, allocator<i32>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleI8, allocator<TupleI8>> as ConstructMove<*const list<TupleI8, allocator<TupleI8>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> as ConstructMove<*const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleI8Variant, allocator<TupleI8Variant>> as ConstructMove<*const list<TupleI8Variant, allocator<TupleI8Variant>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> as ConstructMove<*const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, __c: *const Self) = Self::construct_copy_2);

impl<_Tp: Copy> ConstructMove<*mut list<_Tp, allocator<_Tp>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for list<_Tp, allocator<_Tp>>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, __c: *mut Self) { list::<_Tp, allocator<_Tp>>::construct_move(this, __c) }
}

pub trait Clear: Sized {
    unsafe fn clear(this: *mut Self);
}

pub trait CreateNode<_Tp, T, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
    ) -> *mut __list_node<_Tp>;
}

pub trait CreateNodeI32<_Tp, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: _Args0,
    ) -> *mut __list_node<_Tp>;
}

pub trait CreateNodeBfEntry<_Tp, T, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut T,
    ) -> *mut __list_node<_Tp>;
}

pub trait CreateNodeEntryBuilder<_Tp, T, _Args1, U, _Args0, _Args2>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
        __args_2: *mut _Args1,
        __args_3: *mut U,
    ) -> *mut __list_node<_Tp>;
}

#[cfg(feature = "unittests")]
impl list<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> {
    pub unsafe fn emplace_back_test_body_closure<_Args0: Copy>(
        this: *mut Self,
        __args: *mut _Args0,
    ) -> *mut ThreadWithNewIsolate
    where
        _Args0: rt::Destroy + NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: ConstructTestBodyClosure_2<_Args0>,
    {
        let node = __list_imp::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::__create_node_test_body_closure::<
            _Args0,
        >(
            this as *mut __list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<ThreadWithNewIsolate>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<ThreadWithNewIsolate>>(),
            __args,
        );
        let nl = __list_node::<ThreadWithNewIsolate>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<ThreadWithNewIsolate>::__get_value(node)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(list<CopyableAny, allocator<CopyableAny>> as Insert<CopyableAny>: insert(this: *mut Self, __p: __list_const_iterator<CopyableAny>, __x: *mut CopyableAny) -> __list_iterator<CopyableAny> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(ListElementOfImplCorpusType as Insert<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: insert(this: *mut Self, __p: ListConstIteratorElementOfImplCorpusType, __x: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>) -> ListIteratorElementOfImplCorpusType = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleU8ListU8, allocator<TupleU8ListU8>> as Insert<TupleU8ListU8>: insert(this: *mut Self, __p: __list_const_iterator<TupleU8ListU8>, __x: *mut TupleU8ListU8) -> __list_iterator<TupleU8ListU8> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> as Insert<TupleStringBasicStringCopyableAny>: insert(this: *mut Self, __p: __list_const_iterator<TupleStringBasicStringCopyableAny>, __x: *mut TupleStringBasicStringCopyableAny) -> __list_iterator<TupleStringBasicStringCopyableAny> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as Insert<TupleElementOfImplCorpusTypeVariant>: insert(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeVariant>, __x: *mut TupleElementOfImplCorpusTypeVariant) -> __list_iterator<TupleElementOfImplCorpusTypeVariant> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> as Insert<TupleElementOfImplCorpusTypeVariantList>: insert(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeVariantList>, __x: *mut TupleElementOfImplCorpusTypeVariantList) -> __list_iterator<TupleElementOfImplCorpusTypeVariantList> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as Insert<TupleElementOfImplCorpusTypeVariantVariant>: insert(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeVariantVariant>, __x: *mut TupleElementOfImplCorpusTypeVariantVariant) -> __list_iterator<TupleElementOfImplCorpusTypeVariantVariant> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<VariantVariant, allocator<VariantVariant>> as Insert<VariantVariant>: insert(this: *mut Self, __p: __list_const_iterator<VariantVariant>, __x: *mut VariantVariant) -> __list_iterator<VariantVariant> = Self::insert);
#[cfg(feature = "unittests")]
rt::forward!(list<ElementOfImplCorpusType, allocator<usize>> as Insert<ElementOfImplCorpusType>: insert(this: *mut Self, __p: __list_const_iterator<ElementOfImplCorpusType>, __x: *mut ElementOfImplCorpusType) -> __list_iterator<ElementOfImplCorpusType> = Self::insert_2);
#[cfg(feature = "unittests")]
rt::forward!(list<i32, allocator<i32>> as Insert<i32>: insert(this: *mut Self, __p: __list_const_iterator<i32>, __x: *mut i32) -> __list_iterator<i32> = Self::insert_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleI8, allocator<TupleI8>> as Insert<TupleI8>: insert(this: *mut Self, __p: __list_const_iterator<TupleI8>, __x: *mut TupleI8) -> __list_iterator<TupleI8> = Self::insert_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> as Insert<TupleElementOfImplCorpusTypeU8>: insert(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeU8>, __x: *mut TupleElementOfImplCorpusTypeU8) -> __list_iterator<TupleElementOfImplCorpusTypeU8> = Self::insert_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleI8Variant, allocator<TupleI8Variant>> as Insert<TupleI8Variant>: insert(this: *mut Self, __p: __list_const_iterator<TupleI8Variant>, __x: *mut TupleI8Variant) -> __list_iterator<TupleI8Variant> = Self::insert_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> as Insert<TupleU8ElementOfImplCorpusType>: insert(this: *mut Self, __p: __list_const_iterator<TupleU8ElementOfImplCorpusType>, __x: *mut TupleU8ElementOfImplCorpusType) -> __list_iterator<TupleU8ElementOfImplCorpusType> = Self::insert_2);
#[cfg(feature = "unittests")]
rt::forward!(list<CopyableAny, allocator<CopyableAny>> as Erase<CopyableAny>: erase(this: *mut Self, __p: __list_const_iterator<CopyableAny>) -> __list_iterator<CopyableAny> = Self::erase_2);
#[cfg(feature = "unittests")]
rt::forward!(list<PairTask, allocator<PairTask>> as Erase<PairTask>: erase(this: *mut Self, __p: __list_const_iterator<PairTask>) -> __list_iterator<PairTask> = Self::erase_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleU8ListU8, allocator<TupleU8ListU8>> as Erase<TupleU8ListU8>: erase(this: *mut Self, __p: __list_const_iterator<TupleU8ListU8>) -> __list_iterator<TupleU8ListU8> = Self::erase_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> as Erase<TupleStringBasicStringCopyableAny>: erase(this: *mut Self, __p: __list_const_iterator<TupleStringBasicStringCopyableAny>) -> __list_iterator<TupleStringBasicStringCopyableAny> = Self::erase_2);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> as Erase<TupleElementOfImplCorpusTypeVariantList>: erase(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeVariantList>) -> __list_iterator<TupleElementOfImplCorpusTypeVariantList> = Self::erase_2);
#[cfg(feature = "unittests")]
rt::forward!(list<VariantVariant, allocator<VariantVariant>> as Erase<VariantVariant>: erase(this: *mut Self, __p: __list_const_iterator<VariantVariant>) -> __list_iterator<VariantVariant> = Self::erase_2);
#[cfg(feature = "unittests")]
rt::forward!(list<ElementOfImplCorpusType, allocator<usize>> as Erase<ElementOfImplCorpusType>: erase(this: *mut Self, __p: __list_const_iterator<ElementOfImplCorpusType>) -> __list_iterator<ElementOfImplCorpusType> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<i32, allocator<i32>> as Erase<i32>: erase(this: *mut Self, __p: __list_const_iterator<i32>) -> __list_iterator<i32> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleI8, allocator<TupleI8>> as Erase<TupleI8>: erase(this: *mut Self, __p: __list_const_iterator<TupleI8>) -> __list_iterator<TupleI8> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(ListElementOfImplCorpusType as Erase<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: erase(this: *mut Self, __p: ListConstIteratorElementOfImplCorpusType) -> ListIteratorElementOfImplCorpusType = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> as Erase<TupleElementOfImplCorpusTypeU8>: erase(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeU8>) -> __list_iterator<TupleElementOfImplCorpusTypeU8> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleI8Variant, allocator<TupleI8Variant>> as Erase<TupleI8Variant>: erase(this: *mut Self, __p: __list_const_iterator<TupleI8Variant>) -> __list_iterator<TupleI8Variant> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as Erase<TupleElementOfImplCorpusTypeVariant>: erase(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeVariant>) -> __list_iterator<TupleElementOfImplCorpusTypeVariant> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as Erase<TupleElementOfImplCorpusTypeVariantVariant>: erase(this: *mut Self, __p: __list_const_iterator<TupleElementOfImplCorpusTypeVariantVariant>) -> __list_iterator<TupleElementOfImplCorpusTypeVariantVariant> = Self::erase);
#[cfg(feature = "unittests")]
rt::forward!(list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> as Erase<TupleU8ElementOfImplCorpusType>: erase(this: *mut Self, __p: __list_const_iterator<TupleU8ElementOfImplCorpusType>) -> __list_iterator<TupleU8ElementOfImplCorpusType> = Self::erase);
