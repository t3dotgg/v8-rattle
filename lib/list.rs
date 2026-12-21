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
use crate::lib::memory::{
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType, ConstructAtChunkSourceChunk, Deallocate, DestroyAt,
    __allocation_guard, __construct_at_with_2_args_2, __destroy_at_list_node, allocator, allocator_traits,
    default_delete, pointer_traits, shared_ptr, unique_ptr,
};
use crate::lib::tuple::tuple_4;
use crate::lib::type_traits::false_type;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::small_vector::NewWithObject;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::New;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocationGuardThreadWithNewIsolate;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::__construct_at_i32_ptr;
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
use crate::lib::functional::{ConstructTestBodyClosure_2, __policy_func, __policy_storage};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    AllocationGuardElementOfImplCorpusTypeAllocator, AllocationGuardI32Allocator, NewMove, __construct_at_list_node,
};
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
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneIntAllocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base<_Tp> {
    pub __prev: Ptr<__list_node_base<_Tp>>,
    pub __next: Ptr<__list_node_base<_Tp>>,
    pub _of: PhantomData<_Tp>,
}

pub type ListNodeBaseElementOfImplCorpusType =
    __list_node_base<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_node_base<_Tp> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().__prev = self.__self();
        self.m().__next = self.__self();
    }

    #[inline]
    pub unsafe fn new(__prev: Ptr<Self>, __next: Ptr<Self>) -> Self { Self { __prev, __next, _of: PhantomData } }

    #[inline]
    pub unsafe fn __self(&self) -> Ptr<Self> { pointer_traits::pointer_to(self.p()) }

    #[inline]
    pub unsafe fn __as_node(&self) -> Ptr<__list_node<_Tp>> {
        pointer_traits::<Ptr<__list_node<_Tp>>>::pointer_to(self.p().cast())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node<_Tp> {
    pub base: __list_node_base<_Tp>,
    pub __value: _Tp,
}

rt::derives!([_Tp: Copy] __list_node<_Tp>, base: __list_node_base<_Tp>);

pub type ListNodeElementOfImplCorpusType =
    __list_node<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_node<_Tp> {
    #[inline]
    pub unsafe fn __get_value(&self) -> Ptr<_Tp> { self.__value.p() }

    #[inline]
    pub unsafe fn new(__prev: Ptr<__list_node_base<_Tp>>, __next: Ptr<__list_node_base<_Tp>>) -> Self {
        Self { base: __list_node_base::new(__prev, __next), __value: rt::room::<_Tp>() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn __as_link(&self) -> Ptr<__list_node_base<_Tp>> {
        pointer_traits::<Ptr<__list_node_base<_Tp>>>::pointer_to(self.p().cast())
    }
}

impl __list_node<usize> {
    #[inline]
    pub unsafe fn new_list_node_base_ptr(
        __prev: Ptr<__list_node_base<usize>>,
        __next: Ptr<__list_node_base<usize>>,
    ) -> Self {
        Self { base: __list_node_base::new(__prev, __next), __value: 0 }
    }
}

impl<_Tp: Copy> NewWithObject<Ptr<__list_node_base<_Tp>>, Ptr<__list_node_base<_Tp>>> for __list_node<_Tp> {
    #[inline(always)]
    unsafe fn new(__prev: Ptr<__list_node_base<_Tp>>, __next: Ptr<__list_node_base<_Tp>>) -> Self {
        __list_node::<_Tp>::new(__prev, __next)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_iterator<_Tp> {
    pub __ptr: Ptr<__list_node_base<_Tp>>,
    pub _of: PhantomData<_Tp>,
}

pub type ListIteratorElementOfImplCorpusType =
    __list_iterator<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_iterator<_Tp> {
    #[inline]
    pub unsafe fn new(__p: Ptr<__list_node_base<_Tp>>) -> Self { Self { __ptr: __p, _of: PhantomData } }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<_Tp> { self.__ptr.__as_node().__get_value() }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<_Tp> { pointer_traits::pointer_to(self.__ptr.__as_node().__get_value()) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__ptr = self.__ptr.__next;
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().__ptr = self.__ptr.__prev;
        self.p()
    }
}

#[inline]
pub unsafe fn eq<_Tp: Copy>(__x: __list_iterator<_Tp>, __y: __list_iterator<_Tp>) -> bool { __x.__ptr == __y.__ptr }

#[inline]
pub unsafe fn ne<_Tp: Copy>(__x: __list_iterator<_Tp>, __y: __list_iterator<_Tp>) -> bool { !eq(__x, __y) }

rt::leads!([_Tp: Copy] __list_iterator<_Tp> => _Tp, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_const_iterator<_Tp> {
    pub __ptr: Ptr<__list_node_base<_Tp>>,
    pub _of: PhantomData<_Tp>,
}

pub type ListConstIteratorElementOfImplCorpusType =
    __list_const_iterator<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

impl<_Tp: Copy> __list_const_iterator<_Tp> {
    #[inline]
    pub unsafe fn new(__p: Ptr<__list_node_base<_Tp>>) -> Self { Self { __ptr: __p, _of: PhantomData } }

    #[inline]
    pub unsafe fn from___list_iterator(__p: __list_iterator<_Tp>) -> Self {
        Self { __ptr: __p.__ptr, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<_Tp> { self.__ptr.__as_node().__get_value() }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__ptr = self.__ptr.__next;
        self.p()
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
    !eq_list_const_iterator(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp<_Tp, _Alloc> {
    pub __end: __list_node_base<_Tp>,
    pub __size: usize,
    pub _of: PhantomData<(_Tp, _Alloc)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_2<_Tp, _Alloc, T> {
    pub __end: __list_node_base<_Tp>,
    pub __size: usize,
    pub __node_alloc: T,
    pub _of: PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type ListImpI32 = __list_imp_2<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type ListImpZoneIntAllocator = __list_imp_2<i32, ZoneIntAllocator, ZoneAllocator<__list_node<i32>>>;

pub type ListImpI8 = __list_imp<pair<i8, Ptr<i8>>, allocator<pair<i8, Ptr<i8>>>>;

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
    __list_imp_2<Ptr<Lookaround>, ZoneAllocator<Ptr<Lookaround>>, ZoneAllocator<__list_node<Ptr<Lookaround>>>>;

impl<_Tp: Copy, _Alloc: Copy> __list_imp<_Tp, _Alloc> {
    #[inline]
    pub unsafe fn __end_as_link(&self) -> Ptr<__list_node_base<_Tp>> { pointer_traits::pointer_to(self.__end.p()) }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn __delete_node_list_node_ptr<T: Copy>(&self, __node: Ptr<__list_node<_Tp>>)
    where
        allocator_traits<T>: Deallocate<T, __list_node<_Tp>>,
    {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        <allocator_traits<T> as Deallocate<T, __list_node<_Tp>>>::deallocate(self.__end.p().cast(), __node, 1);
    }

    /// Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(__f: Ptr<__list_node_base<_Tp>>, __l: Ptr<__list_node_base<_Tp>>) {
        __f.__prev.m().__next = __l.__next;
        __l.__next.m().__prev = __f.__prev;
    }

    pub unsafe fn destroy<T: Copy>(&self)
    where
        Self: DeleteNode<_Tp, T>,
    {
        self.clear::<T>();
    }

    pub unsafe fn clear<T: Copy>(&self)
    where
        Self: DeleteNode<_Tp, T>,
    {
        if !self.empty() {
            let mut f = self.__end.__next;
            let l = self.__end_as_link();
            Self::__unlink_nodes(f, l.__prev);
            self.m().__size = 0;
            while f != l {
                let np = f.__as_node();
                f = f.__next;
                <Self as DeleteNode<_Tp, T>>::__delete_node(self, np);
            }
        }
    }
}

impl<_Tp: Copy, _Alloc: Copy, T: Copy> __list_imp_2<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn __end_as_link(&self) -> Ptr<__list_node_base<_Tp>> { pointer_traits::pointer_to(self.__end.p()) }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn begin(&self) -> __list_iterator<_Tp> { __list_iterator::new(self.__end.__next) }

    #[inline]
    pub unsafe fn end(&self) -> __list_iterator<_Tp> { __list_iterator::new(self.__end_as_link()) }

    #[inline]
    pub unsafe fn __unlink_nodes(__f: Ptr<__list_node_base<_Tp>>, __l: Ptr<__list_node_base<_Tp>>) {
        __f.__prev.m().__next = __l.__next;
        __l.__next.m().__prev = __f.__prev;
    }

    #[inline]
    pub unsafe fn construct(&self, __a: _Alloc)
    where
        T: New<_Alloc, _Tp>,
    {
        self.__end.construct();
        self.m().__size = 0;
        self.m().__node_alloc = <T as New<_Alloc, _Tp>>::new(__a);
    }

    pub unsafe fn destroy_2(&self)
    where
        Self: DeleteNodeI32<_Tp>,
    {
        self.clear_2();
    }

    pub unsafe fn clear_2(&self)
    where
        Self: DeleteNodeI32<_Tp>,
    {
        if !self.empty() {
            let mut f = self.__end.__next;
            let l = self.__end_as_link();
            Self::__unlink_nodes(f, l.__prev);
            self.m().__size = 0;
            while f != l {
                let np = f.__as_node();
                f = f.__next;
                <Self as DeleteNodeI32<_Tp>>::__delete_node(self, np);
            }
        }
    }
}

impl<_Tp: Copy> __list_imp<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn begin_mut(&self) -> __list_iterator<_Tp> { __list_iterator::new(self.__end.__next) }

    #[inline]
    pub unsafe fn begin(&self) -> __list_const_iterator<_Tp> { __list_const_iterator::new(self.__end.__next) }

    #[inline]
    pub unsafe fn end_mut(&self) -> __list_iterator<_Tp> { __list_iterator::new(self.__end_as_link()) }

    #[inline]
    pub unsafe fn end(&self) -> __list_const_iterator<_Tp> { __list_const_iterator::new(self.__end_as_link()) }

    #[inline]
    pub unsafe fn __move_assign_alloc(&self, __c: Ptr<Self>) {
        self.__move_assign_alloc_with_true_type(__c, rt::zeroed!(false_type));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __create_node<_Args0: Copy>(
        &self,
        __prev: Ptr<__list_node_base<_Tp>>,
        __next: Ptr<__list_node_base<_Tp>>,
        __args: Ptr<_Tp>,
    ) -> Ptr<__list_node<_Tp>>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Args0, 0, 0, false>,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            __args,
        );
        guard.__release_ptr()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __create_node_list_node_base_ptr<_Args0: Copy, T: Copy>(
        &self,
        __prev: Ptr<__list_node_base<_Tp>>,
        __next: Ptr<__list_node_base<_Tp>>,
        __args: Ptr<T>,
    ) -> Ptr<__list_node<_Tp>>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        rt::object!(
            guard = __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::construct(
                allocator::<__list_node<_Tp>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }

    #[inline]
    pub unsafe fn __delete_node(&self, __node: Ptr<__list_node<_Tp>>)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<_Tp>>>::destroy::<_Tp, allocator<__list_node<_Tp>>, ()>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: PhantomData },
            __node.__get_value(),
        );
        __destroy_at_list_node(__node);
        allocator_traits::<allocator<__list_node<_Tp>>>::deallocate(self.__end.p().cast(), __node, 1);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(&self, __c: Ptr<Self>, p2: false_type) {}

    #[inline]
    pub unsafe fn construct(&self) {
        self.__end.construct();
        self.m().__size = 0;
    }

    #[inline]
    pub unsafe fn construct_from___list_node(&self, __a: allocator<__list_node<_Tp>>) {
        self.__end.construct();
        self.m().__size = 0;
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __list_imp<ElementOfImplCorpusType, allocator<usize>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __create_node_element_of_impl_corpus_type<_Args0: Copy>(
        &self,
        __prev: Ptr<__list_node_base<usize>>,
        __next: Ptr<__list_node_base<usize>>,
        __args: Ptr<ElementOfImplCorpusType>,
    ) -> Ptr<__list_node<usize>> {
        rt::object!(
            guard = AllocationGuardElementOfImplCorpusTypeAllocator::construct(
                allocator::<__list_node<usize>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_list_node(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<usize>>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            allocator::<__list_node<usize>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __list_imp<i32, allocator<i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __create_node_i32_list_node_base<_Args0: Copy>(
        &self,
        __prev: Ptr<__list_node_base<i32>>,
        __next: Ptr<__list_node_base<i32>>,
        __args: Ptr<i32>,
    ) -> Ptr<__list_node<i32>> {
        rt::object!(
            guard = AllocationGuardI32Allocator::construct(
                allocator::<__list_node<i32>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<i32>>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            allocator::<__list_node<i32>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
    #[inline]
    pub unsafe fn __create_node<_Args0: Copy, T: Copy>(
        &self,
        __prev: Ptr<__list_node_base<_Tp>>,
        __next: Ptr<__list_node_base<_Tp>>,
        __args: Ptr<T>,
    ) -> Ptr<__list_node<_Tp>>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        rt::local!(
            guard = __allocation_guard::<ZoneAllocator<__list_node<_Tp>>, __list_node<_Tp>>::construct_2(
                self.__node_alloc,
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<_Tp>>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            self.__node_alloc.p(),
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }

    pub unsafe fn destroy(&self) { self.clear(); }

    pub unsafe fn clear(&self) {
        if !self.empty() {
            let mut f = self.__end.__next;
            let l = self.__end_as_link();
            Self::__unlink_nodes(f, l.__prev);
            self.m().__size = 0;
            f = l;
        }
    }
}

#[cfg(feature = "unittests")]
impl __list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> {
    #[inline]
    pub unsafe fn __create_node_thread_with_new_isolate<_Args0: Copy>(
        &self,
        __prev: Ptr<__list_node_base<ThreadWithNewIsolate>>,
        __next: Ptr<__list_node_base<ThreadWithNewIsolate>>,
        __args: Ptr<_Args0>,
    ) -> Ptr<__list_node<ThreadWithNewIsolate>>
    where
        _Args0: rt::Destroy + NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: ConstructTestBodyClosure_2<_Args0>,
    {
        rt::object!(
            guard = AllocationGuardThreadWithNewIsolate::construct(
                allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<ThreadWithNewIsolate>>>::construct_with_arg_2(
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            __args,
        );
        guard.__release_ptr()
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<CopyableAny, CopyableAny, T> for __list_imp<CopyableAny, allocator<CopyableAny>>
where
    Ptr<CopyableAny>: ConstructAtChunkSourceChunk<Ptr<CopyableAny>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<CopyableAny>>,
        __next: Ptr<__list_node_base<CopyableAny>>,
        __args: Ptr<CopyableAny>,
    ) -> Ptr<__list_node<CopyableAny>> {
        __list_imp::<CopyableAny, allocator<CopyableAny>>::__create_node::<T>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ListImpAsyncStackTrace as CreateNode<shared_ptr<AsyncStackTrace>, shared_ptr<AsyncStackTrace>, shared_ptr<AsyncStackTrace>>: __create_node(&self, __prev: Ptr<__list_node_base<shared_ptr<AsyncStackTrace>>>, __next: Ptr<__list_node_base<shared_ptr<AsyncStackTrace>>>, __args: Ptr<shared_ptr<AsyncStackTrace>>) -> Ptr<__list_node<shared_ptr<AsyncStackTrace>>> = Self::__create_node::<shared_ptr<AsyncStackTrace>>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    CreateNode<
        tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        T,
    > for ListImpElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<ListNodeBaseElementOfImplCorpusType>,
        __next: Ptr<ListNodeBaseElementOfImplCorpusType>,
        __args: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
    ) -> Ptr<ListNodeElementOfImplCorpusType> {
        ListImpElementOfImplCorpusType::__create_node::<T>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleU8ListU8, TupleU8ListU8, T> for __list_imp<TupleU8ListU8, allocator<TupleU8ListU8>>
where
    Ptr<TupleU8ListU8>: ConstructAtChunkSourceChunk<Ptr<TupleU8ListU8>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleU8ListU8>>,
        __next: Ptr<__list_node_base<TupleU8ListU8>>,
        __args: Ptr<TupleU8ListU8>,
    ) -> Ptr<__list_node<TupleU8ListU8>> {
        __list_imp::<TupleU8ListU8, allocator<TupleU8ListU8>>::__create_node::<T>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleStringBasicStringCopyableAny, TupleStringBasicStringCopyableAny, T>
    for __list_imp<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>
where
    Ptr<TupleStringBasicStringCopyableAny>:
        ConstructAtChunkSourceChunk<Ptr<TupleStringBasicStringCopyableAny>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleStringBasicStringCopyableAny>>,
        __next: Ptr<__list_node_base<TupleStringBasicStringCopyableAny>>,
        __args: Ptr<TupleStringBasicStringCopyableAny>,
    ) -> Ptr<__list_node<TupleStringBasicStringCopyableAny>> {
        __list_imp::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::__create_node::<T>(
            self, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariant, T>
    for __list_imp<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleElementOfImplCorpusTypeVariant>>,
        __next: Ptr<__list_node_base<TupleElementOfImplCorpusTypeVariant>>,
        __args: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) -> Ptr<__list_node<TupleElementOfImplCorpusTypeVariant>> {
        __list_imp::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::__create_node::<
            T,
        >(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplCorpusTypeVariantList, T>
    for __list_imp<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>
where
    Ptr<TupleElementOfImplCorpusTypeVariantList>:
        ConstructAtChunkSourceChunk<Ptr<TupleElementOfImplCorpusTypeVariantList>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleElementOfImplCorpusTypeVariantList>>,
        __next: Ptr<__list_node_base<TupleElementOfImplCorpusTypeVariantList>>,
        __args: Ptr<TupleElementOfImplCorpusTypeVariantList>,
    ) -> Ptr<__list_node<TupleElementOfImplCorpusTypeVariantList>> {
        __list_imp::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__create_node::<T>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleElementOfImplCorpusTypeVariantVariant, TupleElementOfImplCorpusTypeVariantVariant, T>
    for __list_imp<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleElementOfImplCorpusTypeVariantVariant>>,
        __next: Ptr<__list_node_base<TupleElementOfImplCorpusTypeVariantVariant>>,
        __args: Ptr<TupleElementOfImplCorpusTypeVariantVariant>,
    ) -> Ptr<__list_node<TupleElementOfImplCorpusTypeVariantVariant>> {
        __list_imp::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::__create_node::<T>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ListImpBasicBlockProfilerData as CreateNode<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>, unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>, unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>: __create_node(&self, __prev: Ptr<__list_node_base<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>>, __next: Ptr<__list_node_base<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>>, __args: Ptr<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>) -> Ptr<__list_node<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>> = Self::__create_node::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>);

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<VariantVariant, VariantVariant, T> for __list_imp<VariantVariant, allocator<VariantVariant>>
where
    Ptr<VariantVariant>: ConstructAtChunkSourceChunk<Ptr<VariantVariant>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<VariantVariant>>,
        __next: Ptr<__list_node_base<VariantVariant>>,
        __args: Ptr<VariantVariant>,
    ) -> Ptr<__list_node<VariantVariant>> {
        __list_imp::<VariantVariant, allocator<VariantVariant>>::__create_node::<T>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "testing")]
rt::forward!(ListImpU16 as CreateNode<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>: __create_node(&self, __prev: Ptr<__list_node_base<vector<u16, allocator<u16>>>>, __next: Ptr<__list_node_base<vector<u16, allocator<u16>>>>, __args: Ptr<vector<u16, allocator<u16>>>) -> Ptr<__list_node<vector<u16, allocator<u16>>>> = Self::__create_node::<vector<u16, allocator<u16>>>);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>> as CreateNode<MemoryMeasurementRequest, MemoryMeasurementRequest, MemoryMeasurementRequest>: __create_node(&self, __prev: Ptr<__list_node_base<MemoryMeasurementRequest>>, __next: Ptr<__list_node_base<MemoryMeasurementRequest>>, __args: Ptr<MemoryMeasurementRequest>) -> Ptr<__list_node<MemoryMeasurementRequest>> = Self::__create_node::<MemoryMeasurementRequest>);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> CreateNode<ElementOfImplCorpusType, ElementOfImplCorpusType, _Args0>
    for __list_imp<ElementOfImplCorpusType, allocator<usize>>
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<usize>>,
        __next: Ptr<__list_node_base<usize>>,
        __args: Ptr<ElementOfImplCorpusType>,
    ) -> Ptr<__list_node<usize>> {
        __list_imp::<ElementOfImplCorpusType, allocator<usize>>::__create_node_element_of_impl_corpus_type::<_Args0>(
            self, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<_Args0: Copy> CreateNode<i32, i32, _Args0> for __list_imp<i32, allocator<i32>> {
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<i32>>,
        __next: Ptr<__list_node_base<i32>>,
        __args: Ptr<i32>,
    ) -> Ptr<__list_node<i32>> {
        __list_imp::<i32, allocator<i32>>::__create_node_i32_list_node_base::<_Args0>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ListImpI32 as CreateNodeI32<i32, Ptr<i32>>: __create_node(&self, __prev: Ptr<__list_node_base<i32>>, __next: Ptr<__list_node_base<i32>>, __args: Ptr<i32>) -> Ptr<__list_node<i32>> = Self::__create_node);
#[cfg(feature = "unittests")]
rt::forward!(ListImpZoneIntAllocator as CreateNodeI32<i32, Ptr<i32>>: __create_node(&self, __prev: Ptr<__list_node_base<i32>>, __next: Ptr<__list_node_base<i32>>, __args: Ptr<i32>) -> Ptr<__list_node<i32>> = Self::__create_node_i32);
#[cfg(feature = "testing")]
rt::forward!(ListImpI8 as CreateNode<pair<i8, Ptr<i8>>, pair<i8, Ptr<i8>>, pair<i8, Ptr<i8>>>: __create_node(&self, __prev: Ptr<__list_node_base<pair<i8, Ptr<i8>>>>, __next: Ptr<__list_node_base<pair<i8, Ptr<i8>>>>, __args: Ptr<pair<i8, Ptr<i8>>>) -> Ptr<__list_node<pair<i8, Ptr<i8>>>> = Self::__create_node_list_node_base_ptr::<pair<i8, Ptr<i8>>, pair<i8, Ptr<i8>>>);

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleI8, TupleI8, T> for __list_imp<TupleI8, allocator<TupleI8>> {
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleI8>>,
        __next: Ptr<__list_node_base<TupleI8>>,
        __args: Ptr<TupleI8>,
    ) -> Ptr<__list_node<TupleI8>> {
        __list_imp::<TupleI8, allocator<TupleI8>>::__create_node_list_node_base_ptr::<T, TupleI8>(
            self, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeU8, T>
    for __list_imp<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleElementOfImplCorpusTypeU8>>,
        __next: Ptr<__list_node_base<TupleElementOfImplCorpusTypeU8>>,
        __args: Ptr<TupleElementOfImplCorpusTypeU8>,
    ) -> Ptr<__list_node<TupleElementOfImplCorpusTypeU8>> {
        __list_imp::<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>::__create_node_list_node_base_ptr::<T, TupleElementOfImplCorpusTypeU8>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleI8Variant, TupleI8Variant, T> for __list_imp<TupleI8Variant, allocator<TupleI8Variant>> {
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleI8Variant>>,
        __next: Ptr<__list_node_base<TupleI8Variant>>,
        __args: Ptr<TupleI8Variant>,
    ) -> Ptr<__list_node<TupleI8Variant>> {
        __list_imp::<TupleI8Variant, allocator<TupleI8Variant>>::__create_node_list_node_base_ptr::<T, TupleI8Variant>(
            self, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateNode<TupleU8ElementOfImplCorpusType, TupleU8ElementOfImplCorpusType, T>
    for __list_imp<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<TupleU8ElementOfImplCorpusType>>,
        __next: Ptr<__list_node_base<TupleU8ElementOfImplCorpusType>>,
        __args: Ptr<TupleU8ElementOfImplCorpusType>,
    ) -> Ptr<__list_node<TupleU8ElementOfImplCorpusType>> {
        __list_imp::<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>::__create_node_list_node_base_ptr::<T, TupleU8ElementOfImplCorpusType>(self, __prev, __next, __args)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(__list_imp<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> as CreateNode<CodeAssemblerLabel, Ptr<ArrayBuiltinsAssembler>, Ptr<ArrayBuiltinsAssembler>>: __create_node(&self, __prev: Ptr<__list_node_base<CodeAssemblerLabel>>, __next: Ptr<__list_node_base<CodeAssemblerLabel>>, __args: Ptr<Ptr<ArrayBuiltinsAssembler>>) -> Ptr<__list_node<CodeAssemblerLabel>> = Self::__create_node_list_node_base_ptr::<Ptr<ArrayBuiltinsAssembler>, Ptr<ArrayBuiltinsAssembler>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<usize, StrongRootAllocatorUsize> as CreateNode<usize, usize, usize>: __create_node(&self, __prev: Ptr<__list_node_base<usize>>, __next: Ptr<__list_node_base<usize>>, __args: Ptr<usize>) -> Ptr<__list_node<usize>> = Self::__create_node);
#[cfg(feature = "mksnapshot")]
rt::forward!(__list_imp<RootIndex, allocator<RootIndex>> as CreateNode<RootIndex, RootIndex, Ptr<RootIndex>>: __create_node(&self, __prev: Ptr<__list_node_base<RootIndex>>, __next: Ptr<__list_node_base<RootIndex>>, __args: Ptr<RootIndex>) -> Ptr<__list_node<RootIndex>> = Self::__create_node_root_index);
#[cfg(feature = "v8")]
rt::forward!(ListImpLookaround as CreateNodeI32<Ptr<Lookaround>, Ptr<Ptr<Lookaround>>>: __create_node(&self, __prev: Ptr<__list_node_base<Ptr<Lookaround>>>, __next: Ptr<__list_node_base<Ptr<Lookaround>>>, __args: Ptr<Ptr<Lookaround>>) -> Ptr<__list_node<Ptr<Lookaround>>> = Self::__create_node_lookaround);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>> as CreateNodeEntryBuilder<DebugSideTableBuilderEntryBuilder, i32, i32, vector<EntryValue, allocator<EntryValue>>, Ptr<i32>, vector<EntryValue, allocator<EntryValue>>>: __create_node(&self, __prev: Ptr<__list_node_base<DebugSideTableBuilderEntryBuilder>>, __next: Ptr<__list_node_base<DebugSideTableBuilderEntryBuilder>>, __args: Ptr<i32>, __args_2: Ptr<i32>, __args_3: Ptr<vector<EntryValue, allocator<EntryValue>>>) -> Ptr<__list_node<DebugSideTableBuilderEntryBuilder>> = Self::__create_node_i32);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<JumpTableRunner, allocator<JumpTableRunner>> as CreateNodeEntryBuilder<JumpTableRunner, Ptr<Isolate>, usize, i32, Ptr<Isolate>, Ptr<i32>>: __create_node(&self, __prev: Ptr<__list_node_base<JumpTableRunner>>, __next: Ptr<__list_node_base<JumpTableRunner>>, __args: Ptr<Ptr<Isolate>>, __args_2: Ptr<usize>, __args_3: Ptr<i32>) -> Ptr<__list_node<JumpTableRunner>> = Self::__create_node_usize);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> CreateNode<ThreadWithNewIsolate, _Args0, _Args0>
    for __list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>
where
    _Args0: rt::Destroy + NewMove,
    __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: ConstructTestBodyClosure_2<_Args0>,
{
    #[inline(always)]
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<ThreadWithNewIsolate>>,
        __next: Ptr<__list_node_base<ThreadWithNewIsolate>>,
        __args: Ptr<_Args0>,
    ) -> Ptr<__list_node<ThreadWithNewIsolate>> {
        __list_imp::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::__create_node_thread_with_new_isolate::<
            _Args0,
        >(self, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__list_imp<CopyableAny, allocator<CopyableAny>> as DeleteNode<CopyableAny, ()>: __delete_node(&self, __node: Ptr<__list_node<CopyableAny>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<PairTask, allocator<PairTask>> as DeleteNode<PairTask, ()>: __delete_node(&self, __node: Ptr<__list_node<PairTask>>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(ListImpAsyncStackTrace as DeleteNode<shared_ptr<AsyncStackTrace>, ()>: __delete_node(&self, __node: Ptr<__list_node<shared_ptr<AsyncStackTrace>>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleU8ListU8, allocator<TupleU8ListU8>> as DeleteNode<TupleU8ListU8, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleU8ListU8>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> as DeleteNode<TupleStringBasicStringCopyableAny, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleStringBasicStringCopyableAny>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> as DeleteNode<TupleElementOfImplCorpusTypeVariantList, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleElementOfImplCorpusTypeVariantList>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<VariantVariant, allocator<VariantVariant>> as DeleteNode<VariantVariant, ()>: __delete_node(&self, __node: Ptr<__list_node<VariantVariant>>) = Self::__delete_node);
rt::forward!(ListImpU16 as DeleteNode<vector<u16, allocator<u16>>, ()>: __delete_node(&self, __node: Ptr<__list_node<vector<u16, allocator<u16>>>>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>> as DeleteNode<MemoryMeasurementRequest, ()>: __delete_node(&self, __node: Ptr<__list_node<MemoryMeasurementRequest>>) = Self::__delete_node);
#[cfg(feature = "builtins")]
rt::forward!(__list_imp<CodeAssemblerLabel, allocator<CodeAssemblerLabel>> as DeleteNode<CodeAssemblerLabel, ()>: __delete_node(&self, __node: Ptr<__list_node<CodeAssemblerLabel>>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(__list_imp<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>> as DeleteNode<DebugSideTableBuilderEntryBuilder, ()>: __delete_node(&self, __node: Ptr<__list_node<DebugSideTableBuilderEntryBuilder>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<JumpTablePatcher, allocator<JumpTablePatcher>> as DeleteNode<JumpTablePatcher, ()>: __delete_node(&self, __node: Ptr<__list_node<JumpTablePatcher>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<JumpTableRunner, allocator<JumpTableRunner>> as DeleteNode<JumpTableRunner, ()>: __delete_node(&self, __node: Ptr<__list_node<JumpTableRunner>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> as DeleteNode<ThreadWithNewIsolate, ()>: __delete_node(&self, __node: Ptr<__list_node<ThreadWithNewIsolate>>) = Self::__delete_node);

impl<T: Copy, U: Copy> DeleteNode<usize, U> for __list_imp<usize, T>
where
    allocator_traits<U>: Deallocate<U, __list_node<usize>>,
{
    #[inline(always)]
    unsafe fn __delete_node(&self, __node: Ptr<__list_node<usize>>) {
        __list_imp::<usize, T>::__delete_node_list_node_ptr::<U>(self, __node)
    }
}

rt::forward!(__list_imp<i32, allocator<i32>> as DeleteNode<i32, ()>: __delete_node(&self, __node: Ptr<__list_node<i32>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<i32>>>);
rt::forward!(ListImpI8 as DeleteNode<pair<i8, Ptr<i8>>, ()>: __delete_node(&self, __node: Ptr<__list_node<pair<i8, Ptr<i8>>>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<pair<i8, Ptr<i8>>>>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleI8, allocator<TupleI8>> as DeleteNode<TupleI8, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleI8>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<TupleI8>>>);
rt::forward!(ListImpElementOfImplCorpusType as DeleteNode<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, ()>: __delete_node(&self, __node: Ptr<ListNodeElementOfImplCorpusType>) = Self::__delete_node_list_node_ptr::<allocator<ListNodeElementOfImplCorpusType>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> as DeleteNode<TupleElementOfImplCorpusTypeU8, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleElementOfImplCorpusTypeU8>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<TupleElementOfImplCorpusTypeU8>>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleI8Variant, allocator<TupleI8Variant>> as DeleteNode<TupleI8Variant, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleI8Variant>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<TupleI8Variant>>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> as DeleteNode<TupleElementOfImplCorpusTypeVariant, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleElementOfImplCorpusTypeVariant>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<TupleElementOfImplCorpusTypeVariant>>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> as DeleteNode<TupleElementOfImplCorpusTypeVariantVariant, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleElementOfImplCorpusTypeVariantVariant>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<TupleElementOfImplCorpusTypeVariantVariant>>>);
#[cfg(feature = "unittests")]
rt::forward!(__list_imp<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> as DeleteNode<TupleU8ElementOfImplCorpusType, ()>: __delete_node(&self, __node: Ptr<__list_node<TupleU8ElementOfImplCorpusType>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<TupleU8ElementOfImplCorpusType>>>);
#[cfg(feature = "mksnapshot")]
rt::forward!(__list_imp<RootIndex, allocator<RootIndex>> as DeleteNode<RootIndex, ()>: __delete_node(&self, __node: Ptr<__list_node<RootIndex>>) = Self::__delete_node_list_node_ptr::<allocator<__list_node<RootIndex>>>);
#[cfg(feature = "unittests")]
rt::forward!(ListImpI32 as DeleteNodeI32<i32>: __delete_node(&self, __node: Ptr<__list_node<i32>>) = Self::__delete_node);
#[cfg(feature = "v8")]
rt::forward!(ListImpBFEntry as DeleteNodeI32<BFEntry>: __delete_node(&self, __node: Ptr<__list_node<BFEntry>>) = Self::__delete_node);
#[cfg(feature = "unittests")]
rt::forward!(ListImpI32 as Destroy: destroy(&self) = Self::destroy_2);
#[cfg(feature = "v8")]
rt::forward!(ListImpBFEntry as Destroy: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(ListImpZoneIntAllocator as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(ListImpU32 as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(ListImpBytecodeLabel as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(ListImpLookaround as Destroy: destroy(&self) = Self::destroy);

pub trait DeleteNode<_Tp, T>: Sized {
    unsafe fn __delete_node(&self, __node: Ptr<__list_node<_Tp>>);
}

pub trait DeleteNodeI32<_Tp>: Sized {
    unsafe fn __delete_node(&self, __node: Ptr<__list_node<_Tp>>);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list<_Tp, _Alloc> {
    pub base: __list_imp<_Tp, _Alloc>,
    pub _of: PhantomData<(_Tp, _Alloc)>,
}

rt::derives!([_Tp: Copy, _Alloc: Copy] list<_Tp, _Alloc>, base: __list_imp<_Tp, _Alloc>);

impl<_Tp: Copy, _Alloc: Copy> list<_Tp, _Alloc> {
    #[inline]
    pub unsafe fn destroy<T: Copy>(&self)
    where
        __list_imp<_Tp, _Alloc>: DeleteNode<_Tp, T>,
    {
        __list_imp::<_Tp, _Alloc>::destroy::<T>(self);
    }

    /// Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(&self, __f: Ptr<__list_node_base<_Tp>>, __l: Ptr<__list_node_base<_Tp>>) {
        __l.m().__next = self.__end_as_link();
        __f.m().__prev = self.__end.__prev;
        __f.__prev.m().__next = __f;
        self.m().__end.__prev = __l;
    }

    pub unsafe fn push_back(&self, __x: Ptr<_Tp>)
    where
        __list_imp<_Tp, _Alloc>: CreateNode<_Tp, _Tp, _Tp>,
    {
        let node = <__list_imp<_Tp, _Alloc> as CreateNode<_Tp, _Tp, _Tp>>::__create_node(
            self,
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __x,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_2<_Tp, _Alloc, T> {
    pub base: __list_imp_2<_Tp, _Alloc, T>,
    pub _of: PhantomData<(_Tp, _Alloc)>,
}

rt::derives!([_Tp: Copy, _Alloc: Copy, T: Copy] list_2<_Tp, _Alloc, T>, base: __list_imp_2<_Tp, _Alloc, T>);

#[cfg(feature = "unittests")]
pub type ListI32 = list_2<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

impl<_Tp: Copy, _Alloc: Copy, T: Copy> list_2<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __list_imp_2<_Tp, _Alloc, T>: Destroy,
    {
        <__list_imp_2<_Tp, _Alloc, T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, __a: _Alloc)
    where
        T: New<_Alloc, _Tp>,
    {
        __list_imp_2::<_Tp, _Alloc, T>::construct(self, __a);
    }

    #[inline]
    pub unsafe fn begin(&self) -> __list_iterator<_Tp> { __list_imp_2::<_Tp, _Alloc, T>::begin(self) }

    #[inline]
    pub unsafe fn end(&self) -> __list_iterator<_Tp> { __list_imp_2::<_Tp, _Alloc, T>::end(self) }

    #[inline]
    pub unsafe fn __link_nodes_at_back(&self, __f: Ptr<__list_node_base<_Tp>>, __l: Ptr<__list_node_base<_Tp>>) {
        __l.m().__next = self.__end_as_link();
        __f.m().__prev = self.__end.__prev;
        __f.__prev.m().__next = __f;
        self.m().__end.__prev = __l;
    }

    pub unsafe fn push_back(&self, __x: Ptr<_Tp>)
    where
        __list_imp_2<_Tp, _Alloc, T>: CreateNodeI32<_Tp, Ptr<_Tp>>,
    {
        let node = <__list_imp_2<_Tp, _Alloc, T> as CreateNodeI32<_Tp, Ptr<_Tp>>>::__create_node(
            self,
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __x,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub type ListZoneIntAllocator = list_2<i32, ZoneIntAllocator, ZoneAllocator<__list_node<i32>>>;

pub type ListI8 = list<pair<i8, Ptr<i8>>, allocator<pair<i8, Ptr<i8>>>>;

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
    list_2<Ptr<Lookaround>, ZoneAllocator<Ptr<Lookaround>>, ZoneAllocator<__list_node<Ptr<Lookaround>>>>;

impl<_Tp: Copy> list<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn construct(&self) { __list_imp::<_Tp, allocator<_Tp>>::construct(self); }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn empty(&self) -> bool { __list_imp::<_Tp, allocator<_Tp>>::empty(self) }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __list_iterator<_Tp> { __list_imp::<_Tp, allocator<_Tp>>::begin_mut(self) }

    #[inline]
    pub unsafe fn begin(&self) -> __list_const_iterator<_Tp> { __list_imp::<_Tp, allocator<_Tp>>::begin(self) }

    #[inline]
    pub unsafe fn end_mut(&self) -> __list_iterator<_Tp> { __list_imp::<_Tp, allocator<_Tp>>::end_mut(self) }

    #[inline]
    pub unsafe fn end(&self) -> __list_const_iterator<_Tp> { __list_imp::<_Tp, allocator<_Tp>>::end(self) }

    #[inline]
    pub unsafe fn front_mut(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
                    as *mut i8
            )
        );
        self.__end.__next.__as_node().__get_value()
    }

    #[inline]
    pub unsafe fn back_mut(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
                    as *mut i8
            )
        );
        self.__end.__prev.__as_node().__get_value()
    }

    #[inline]
    pub unsafe fn clear(&self)
    where
        __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp, ()>,
    {
        __list_imp::<_Tp, allocator<_Tp>>::clear::<()>(self);
    }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: Ptr<__list_node_base<_Tp>>,
        __f: Ptr<__list_node_base<_Tp>>,
        __l: Ptr<__list_node_base<_Tp>>,
    ) {
        __p.__prev.m().__next = __f;
        __f.m().__prev = __p.__prev;
        __p.m().__prev = __l;
        __l.m().__next = __p;
    }

    pub unsafe fn construct_copy(&self, __c: Ptr<Self>)
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, _Tp, Ptr<_Tp>>,
    {
        __list_imp::<_Tp, allocator<_Tp>>::construct_from___list_node(
            self,
            allocator_traits::select_on_container_copy_construction(allocator::<__list_node<_Tp>> {
                _empty: 0,
                _of: PhantomData,
            }),
        );
        let i = __c.begin();
        let e = __c.end();
        while ne_list_const_iterator(i, e) {
            self.push_back_copy(i.deref());
            i.inc();
        }
    }

    #[inline]
    pub unsafe fn construct_move(&self, __c: Ptr<Self>) {
        __list_imp::<_Tp, allocator<_Tp>>::construct_from___list_node(
            self,
            *__c.__end.p().cast::<allocator<__list_node<_Tp>>>(),
        );
        self.splice(__list_const_iterator::<_Tp>::from___list_iterator(self.end_mut()), __c);
    }

    #[inline]
    pub unsafe fn assign_move(&self, __c: Ptr<Self>) -> Ptr<Self>
    where
        Self: Clear,
    {
        self.__move_assign(__c, rt::zeroed!(false_type));
        self.p()
    }

    pub unsafe fn __move_assign(&self, __c: Ptr<Self>, p2: false_type)
    where
        Self: Clear,
    {
        <Self as Clear>::clear(self);
        self.__move_assign_alloc(__c.cast());
        self.splice(__list_const_iterator::<_Tp>::from___list_iterator(self.end_mut()), __c);
    }

    pub unsafe fn push_back_copy(&self, __x: Ptr<_Tp>)
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, _Tp, Ptr<_Tp>>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNode<_Tp, _Tp, Ptr<_Tp>>>::__create_node(
            self,
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __x,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
    }

    pub unsafe fn emplace_back<_Args0: Copy>(&self, __args: Ptr<_Args0>) -> Ptr<_Tp>
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, _Args0, _Args0>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNode<_Tp, _Args0, _Args0>>::__create_node(
            self,
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __args,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        node.__get_value()
    }

    pub unsafe fn emplace_back_2<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
        __args_3: Ptr<U>,
    ) -> Ptr<_Tp>
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNodeEntryBuilder<_Tp, T, _Args1, U, Ptr<V>, _Args2>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNodeEntryBuilder<_Tp, T, _Args1, U, Ptr<V>, _Args2>>::__create_node(self, /* prev = */ Ptr::null(), /* next = */ Ptr::null(), __args, __args_2, __args_3);
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        node.__get_value()
    }

    pub unsafe fn insert(&self, __p: __list_const_iterator<_Tp>, __x: Ptr<_Tp>) -> __list_iterator<_Tp>
    where
        __list_imp<_Tp, allocator<_Tp>>: CreateNode<_Tp, _Tp, _Tp>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNode<_Tp, _Tp, _Tp>>::__create_node(
            self,
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __x,
        );
        let nl = node.__as_link();
        Self::__link_nodes(__p.__ptr, nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        __list_iterator::new(nl)
    }

    pub unsafe fn pop_front(&self)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr() as *mut i8
            )
        );
        let n = self.__end.__next;
        __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        self.m().__size = self.__size.wrapping_sub(1);
        self.__delete_node(n.__as_node());
    }

    pub unsafe fn erase<T: Copy>(&self, __p: __list_const_iterator<_Tp>) -> __list_iterator<_Tp>
    where
        __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp, T>,
    {
        rt::check!(ne_list_const_iterator(__p, __list_const_iterator::from___list_iterator(self.end_mut())), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let n = __p.__ptr;
        let r = n.__next;
        __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(n, n);
        self.m().__size = self.__size.wrapping_sub(1);
        <__list_imp<_Tp, allocator<_Tp>> as DeleteNode<_Tp, T>>::__delete_node(self, n.__as_node());
        __list_iterator::new(r)
    }

    pub unsafe fn splice(&self, __p: __list_const_iterator<_Tp>, __c: Ptr<Self>) {
        rt::check!(self.p() != __c, __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr() as *mut i8));
        if !__c.empty() {
            let f = __c.__end.__next;
            let l = __c.__end.__prev;
            __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr, f, l);
            self.m().__size = self.__size.wrapping_add(__c.__size);
            __c.m().__size = 0;
        }
    }

    pub unsafe fn splice_with___list_const_iterator(
        &self,
        __p: __list_const_iterator<_Tp>,
        __c: Ptr<Self>,
        __i: __list_const_iterator<_Tp>,
    ) {
        if __p.__ptr != __i.__ptr && __p.__ptr != __i.__ptr.__next {
            let f = __i.__ptr;
            __list_imp::<_Tp, allocator<_Tp>>::__unlink_nodes(f, f);
            Self::__link_nodes(__p.__ptr, f, f);
            __c.m().__size = __c.__size.wrapping_sub(1);
            self.m().__size = self.__size.wrapping_add(1);
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> list_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
    #[inline]
    pub unsafe fn empty(&self) -> bool {
        __list_imp_2::<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>::empty(self)
    }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:828: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
                    as *mut i8
            )
        );
        self.__end.__next.__as_node().__get_value()
    }

    #[inline]
    pub unsafe fn back(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:836: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
                    as *mut i8
            )
        );
        self.__end.__prev.__as_node().__get_value()
    }

    pub unsafe fn emplace_back<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        let node =
            self.__create_node::<_Args0, T>(/* prev = */ Ptr::null(), /* next = */ Ptr::null(), __args);
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        node.__get_value()
    }
}

impl<_Alloc: Copy, T: Copy> rt::Destroy for list_2<i32, _Alloc, T>
where
    __list_imp_2<i32, _Alloc, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut list_2<i32, _Alloc, T>) { list_2::<i32, _Alloc, T>::destroy(&*this) }
}

#[cfg(feature = "v8")]
rt::forward!(ListAsyncStackTrace as Clear: clear(&self) = Self::clear);
#[cfg(feature = "v8")]
rt::forward!(list<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>> as Clear: clear(&self) = Self::clear);
#[cfg(feature = "torque_base")]
rt::forward!(list<Block, allocator<Block>> as Clear: clear(&self) = Self::clear_block);

pub trait Clear: Sized {
    unsafe fn clear(&self);
}

pub trait CreateNode<_Tp, T, _Args0>: Sized {
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<_Tp>>,
        __next: Ptr<__list_node_base<_Tp>>,
        __args: Ptr<T>,
    ) -> Ptr<__list_node<_Tp>>;
}

pub trait CreateNodeI32<_Tp, _Args0>: Sized {
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<_Tp>>,
        __next: Ptr<__list_node_base<_Tp>>,
        __args: _Args0,
    ) -> Ptr<__list_node<_Tp>>;
}

pub trait CreateNodeEntryBuilder<_Tp, T, _Args1, U, _Args0, _Args2>: Sized {
    unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<_Tp>>,
        __next: Ptr<__list_node_base<_Tp>>,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
        __args_3: Ptr<U>,
    ) -> Ptr<__list_node<_Tp>>;
}
