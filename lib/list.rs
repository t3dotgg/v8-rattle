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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::Size;
use crate::lib::functional::{__policy_func, __policy_storage};
use crate::lib::memory::{
    AllocatorElementOfImplCorpusTypeTupleU8, AllocatorI8PairStr, AllocatorTask, AllocatorU8Tuple, UniquePtrTask,
    __allocation_guard, __construct_at_ptr_ptr, __destroy_at, allocator, allocator_traits, pointer_traits, shared_ptr,
};
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, tuple, tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::pair;
use crate::lib::vector::VectorU16Allocator;
use crate::src::base::small_vector;
use crate::src::base::address_region::New;
use crate::src::base::iterator::Dec;
use crate::src::base::platform::time::TimeTicks;
use crate::src::common::code_memory_access;
use crate::src::sandbox::segmented_table::Inc;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::lib::functional::Construct_12;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    AllocationGuardThreadWithNewIsolate, AllocatorElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
    AllocatorTraitsThreadWithNewIsolate, AllocatorTraitsTupleVariantTupleListTupleVariantListNode,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleBoolElementOfImplCorpusType, TupleCopyableAnyStringBasicString};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantTupleListTupleVariantTupleListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::{ListImpTuple, ListTuple};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::AllocationGuardVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{NewIsolateScope, NewMove, ThreadWithNewIsolate};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "v8")]
use crate::lib::memory::{AllocationGuardBFEntry, AllocatorTraitsBFEntry, UniquePtrBasicBlockProfilerData};
#[cfg(feature = "v8")]
use crate::lib::variant::VariantElementOfImplCorpusTypeI8;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorEntryValue;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalenceBracket;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::heap::StrongRootAllocatorUsize;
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
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_node_base<_Tp> {
    pub __prev: *mut __list_node_base<_Tp>,
    pub __next: *mut __list_node_base<_Tp>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type ListNodeBaseI8 = __list_node_base<pair<i8, *const i8>>;

pub type ListNodeBaseTask = __list_node_base<pair<UniquePtrTask, TimeTicks>>;

pub type ListNodeBaseElementOfImplCorpusTypeTuple = __list_node_base<tuple_2<ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type ListNodeBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    __list_node_base<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type ListNodeBaseU8 = __list_node_base<tuple_2<u8, ElementOfImplCorpusType>>;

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

pub type ListNodeI8 = __list_node<pair<i8, *const i8>>;

pub type ListNodeTask = __list_node<pair<UniquePtrTask, TimeTicks>>;

pub type ListNodeElementOfImplCorpusTypeTuple = __list_node<tuple_2<ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type ListNodeElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    __list_node<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type ListNodeU8 = __list_node<tuple_2<u8, ElementOfImplCorpusType>>;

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

pub type ListIteratorI8 = __list_iterator<pair<i8, *const i8>>;

pub type ListIteratorTask = __list_iterator<pair<UniquePtrTask, TimeTicks>>;

pub type ListIteratorElementOfImplCorpusTypeTuple = __list_iterator<tuple_2<ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type ListIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    __list_iterator<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type ListIteratorU8 = __list_iterator<tuple_2<u8, ElementOfImplCorpusType>>;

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

pub type ListConstIteratorI8 = __list_const_iterator<pair<i8, *const i8>>;

pub type ListConstIteratorTask = __list_const_iterator<pair<UniquePtrTask, TimeTicks>>;

pub type ListConstIteratorElementOfImplCorpusTypeTuple = __list_const_iterator<tuple_2<ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type ListConstIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    __list_const_iterator<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type ListConstIteratorU8 = __list_const_iterator<tuple_2<u8, ElementOfImplCorpusType>>;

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

#[cfg(feature = "unittests")]
pub type ListImpCopyableAny = __list_imp<CopyableAny, allocator<CopyableAny>>;

pub type ListImpElementOfImplCorpusTypeAllocator = __list_imp<ElementOfImplCorpusType, allocator<usize>>;

pub type ListImpI32Allocator = __list_imp<i32, allocator<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __list_imp_2<_Tp, _Alloc, T> {
    pub __end: __list_node_base<_Tp>,
    pub __size: usize,
    pub __node_alloc: T,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type ListImpI32RecyclingZoneAllocator =
    __list_imp_2<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type ListImpZoneIntAllocator = __list_imp_2<i32, ZoneAllocator<i32>, ZoneAllocator<__list_node<i32>>>;

pub type ListImpI8PairAllocator = __list_imp<pair<i8, *const i8>, AllocatorI8PairStr>;

pub type ListImpTask = __list_imp<pair<UniquePtrTask, TimeTicks>, AllocatorTask>;

#[cfg(feature = "v8")]
pub type ListImpAsyncStackTrace = __list_imp<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

pub type ListImpI8TupleAllocator = __list_imp<tuple<i8>, allocator<tuple<i8>>>;

pub type ListImpElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType = __list_imp<
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    allocator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
>;

pub type ListImpElementOfImplCorpusTypeTupleAllocatorU8 =
    __list_imp<tuple_2<ElementOfImplCorpusType, u8>, AllocatorElementOfImplCorpusTypeTupleU8>;

pub type ListImpU8TupleListTupleAllocator = __list_imp<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
>;

#[cfg(feature = "unittests")]
pub type ListImpString = __list_imp<TupleCopyableAnyStringBasicString, allocator<TupleCopyableAnyStringBasicString>>;

#[cfg(feature = "unittests")]
pub type ListImpI8VariantTupleAllocator =
    __list_imp<tuple<VariantElementOfImplCorpusTypeI8>, allocator<tuple<VariantElementOfImplCorpusTypeI8>>>;

#[cfg(feature = "unittests")]
pub type ListImpElementOfImplCorpusTypeTupleVariantTupleAllocator = __list_imp<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    allocator<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
>;

#[cfg(feature = "unittests")]
pub type ListImpVariant = __list_imp<TupleBoolElementOfImplCorpusType, allocator<TupleBoolElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type ListImpElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator = __list_imp<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    AllocatorElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

pub type ListImpU8TupleAllocator = __list_imp<tuple_2<u8, ElementOfImplCorpusType>, AllocatorU8Tuple>;

#[cfg(feature = "v8")]
pub type ListImpBasicBlockProfilerData =
    __list_imp<UniquePtrBasicBlockProfilerData, allocator<UniquePtrBasicBlockProfilerData>>;

pub type ListImpU16 = __list_imp<VectorU16Allocator, allocator<VectorU16Allocator>>;

#[cfg(feature = "v8")]
pub type ListImpU32 = __list_imp_2<u32, ZoneAllocator<u32>, ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type ListImpMemoryMeasurementRequest = __list_imp<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>>;

#[cfg(feature = "mksnapshot")]
pub type ListImpRootIndex = __list_imp<RootIndex, allocator<RootIndex>>;

#[cfg(feature = "builtins")]
pub type ListImpCodeAssemblerLabel = __list_imp<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>;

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

#[cfg(feature = "torque_base")]
pub type ListImpBlock = __list_imp<Block, allocator<Block>>;

#[cfg(feature = "v8")]
pub type ListImpEntryBuilder =
    __list_imp<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>;

#[cfg(feature = "unittests")]
pub type ListImpJumpTablePatcher = __list_imp<JumpTablePatcher, allocator<JumpTablePatcher>>;

#[cfg(feature = "unittests")]
pub type ListImpJumpTableRunner = __list_imp<JumpTableRunner, allocator<JumpTableRunner>>;

#[cfg(feature = "unittests")]
pub type ListImpThreadWithNewIsolate = __list_imp<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>;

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
        T: code_memory_access::New<_Alloc, _Tp>,
    {
        __list_node_base::<_Tp>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
        (*this).__node_alloc = <T as code_memory_access::New<_Alloc, _Tp>>::new(__a);
    }

    pub unsafe fn destroy_2(this: *mut Self)
    where
        Self: DeleteNode_2<_Tp>,
    {
        Self::clear_2(this);
    }

    pub unsafe fn clear_2(this: *mut Self)
    where
        Self: DeleteNode_2<_Tp>,
    {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<_Tp>::__as_node(f);
                f = (*f).__next;
                <Self as DeleteNode_2<_Tp>>::__delete_node(this, np);
            }
        }
    }
}

impl<_Tp: Copy> __list_imp<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> { __list_iterator::<_Tp>::new((*this).__end.__next) }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_const_iterator::<_Tp>::new((*this).__end.__next)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __list_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_const_iterator::<_Tp>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_with_true_type(this, __c, rt::zeroed!(integral_constant<bool>));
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
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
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
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_allocator_ref_6::<_Tp, T, false>(
            allocator::<__list_node<_Tp>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<_Tp>::__get_value(
                __allocation_guard::<allocator<__list_node<_Tp>>, __list_node<_Tp>>::__get(guard),
            ),
            __args,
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
    pub unsafe fn __create_node_tuple_2(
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
    pub unsafe fn __create_node_tuple_3(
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
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_5::<allocator<__list_node<_Tp>>, _Tp>(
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
    pub unsafe fn __create_node_tuple<T: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
    ) -> *mut __list_node<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
        _Tp: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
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
        allocator_traits::<allocator<__list_node<_Tp>>>::construct_ref_4::<allocator<__list_node<_Tp>>, _Tp, T, 0, 0>(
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
    pub unsafe fn __move_assign_alloc_with_true_type(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {}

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

#[cfg(feature = "unittests")]
impl ListImpTuple {
    #[inline]
    pub unsafe fn __create_node<T: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        __next: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        __args: T,
    ) -> *mut __list_node<VariantTupleListTupleVariantTupleListTuple>
    where
        VariantTupleListTupleVariantTupleListTuple: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        rt::object!(
            guard = AllocationGuardVariant::construct(
                allocator::<__list_node<VariantTupleListTupleVariantTupleListTuple>> {
                    _empty: 0,
                    _of: std::marker::PhantomData
                },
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
            __list_node<VariantTupleListTupleVariantTupleListTuple>,
            *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
            *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        >(AllocationGuardVariant::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsTupleVariantTupleListTupleVariantListNode::construct_ref_4::<
            allocator<__list_node<VariantTupleListTupleVariantTupleListTuple>>,
            VariantTupleListTupleVariantTupleListTuple,
            T,
            0,
            0,
        >(
            allocator::<__list_node<VariantTupleListTupleVariantTupleListTuple>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            __list_node::<VariantTupleListTupleVariantTupleListTuple>::__get_value(AllocationGuardVariant::__get(
                guard,
            )),
            __args,
        );
        AllocationGuardVariant::__release_ptr(guard)
    }
}

#[cfg(feature = "v8")]
impl ListImpBFEntry {
    #[inline]
    pub unsafe fn __create_node<T: Copy>(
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
        AllocatorTraitsBFEntry::construct_ptr_ref_2::<T>(
            &raw mut (*this).__node_alloc,
            __list_node::<BFEntry>::__get_value(AllocationGuardBFEntry::__get(guard)),
            *__args,
        );
        AllocationGuardBFEntry::__release_ptr(guard)
    }
}

#[cfg(feature = "unittests")]
impl ListImpThreadWithNewIsolate {
    #[inline]
    pub unsafe fn __create_node_test_body_closure<_Args0: Copy>(
        this: *mut Self,
        __prev: *mut __list_node_base<ThreadWithNewIsolate>,
        __next: *mut __list_node_base<ThreadWithNewIsolate>,
        __args: *mut _Args0,
    ) -> *mut __list_node<ThreadWithNewIsolate>
    where
        _Args0: rt::Destroy + NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: Construct_12<_Args0>,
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
        AllocatorTraitsThreadWithNewIsolate::construct_test_body_closure::<_Args0>(
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<ThreadWithNewIsolate>::__get_value(AllocationGuardThreadWithNewIsolate::__get(guard)),
            __args,
        );
        AllocationGuardThreadWithNewIsolate::__release_ptr(guard)
    }
}

pub trait CreateNode<_Tp, T, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
    ) -> *mut __list_node<_Tp>;
}

pub trait CreateNode_2<_Tp, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: _Args0,
    ) -> *mut __list_node<_Tp>;
}

pub trait CreateNode_3<_Tp, T, _Args0>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: *mut T,
    ) -> *mut __list_node<_Tp>;
}

pub trait CreateNode_4<_Tp, T, _Args1, U, _Args0, _Args2>: Sized {
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<_Tp>,
        __next: *mut __list_node_base<_Tp>,
        __args: T,
        __args_4: *mut _Args1,
        __args_5: *mut U,
    ) -> *mut __list_node<_Tp>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<CopyableAny, T, U> for ListImpCopyableAny
where
    CopyableAny: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<CopyableAny>,
        __next: *mut __list_node_base<CopyableAny>,
        __args: T,
    ) -> *mut __list_node<CopyableAny> {
        ListImpCopyableAny::__create_node::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode<shared_ptr<AsyncStackTrace>, *mut shared_ptr<AsyncStackTrace>, shared_ptr<AsyncStackTrace>>
    for ListImpAsyncStackTrace
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<shared_ptr<AsyncStackTrace>>,
        __next: *mut __list_node_base<shared_ptr<AsyncStackTrace>>,
        __args: *mut shared_ptr<AsyncStackTrace>,
    ) -> *mut __list_node<shared_ptr<AsyncStackTrace>> {
        ListImpAsyncStackTrace::__create_node::<*mut shared_ptr<AsyncStackTrace>>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode<UniquePtrBasicBlockProfilerData, *mut UniquePtrBasicBlockProfilerData, UniquePtrBasicBlockProfilerData>
    for ListImpBasicBlockProfilerData
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<UniquePtrBasicBlockProfilerData>,
        __next: *mut __list_node_base<UniquePtrBasicBlockProfilerData>,
        __args: *mut UniquePtrBasicBlockProfilerData,
    ) -> *mut __list_node<UniquePtrBasicBlockProfilerData> {
        ListImpBasicBlockProfilerData::__create_node::<*mut UniquePtrBasicBlockProfilerData>(
            this, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "testing")]
impl CreateNode<VectorU16Allocator, *mut VectorU16Allocator, VectorU16Allocator> for ListImpU16 {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<VectorU16Allocator>,
        __next: *mut __list_node_base<VectorU16Allocator>,
        __args: *mut VectorU16Allocator,
    ) -> *mut __list_node<VectorU16Allocator> {
        ListImpU16::__create_node::<*mut VectorU16Allocator>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode<MemoryMeasurementRequest, *mut MemoryMeasurementRequest, MemoryMeasurementRequest>
    for ListImpMemoryMeasurementRequest
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<MemoryMeasurementRequest>,
        __next: *mut __list_node_base<MemoryMeasurementRequest>,
        __args: *mut MemoryMeasurementRequest,
    ) -> *mut __list_node<MemoryMeasurementRequest> {
        ListImpMemoryMeasurementRequest::__create_node::<*mut MemoryMeasurementRequest>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl CreateNode_2<i32, *const i32> for ListImpI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        ListImpI32RecyclingZoneAllocator::__create_node(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl CreateNode_2<i32, *const i32> for ListImpZoneIntAllocator {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        ListImpZoneIntAllocator::__create_node(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    CreateNode<
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        *const TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        *const TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    > for ListImpElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
        __next: *mut __list_node_base<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
        __args: *const TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    ) -> *mut __list_node<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
        ListImpElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::__create_node_tuple_3(
            this, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CreateNode<
        tuple<VariantElementOfImplCorpusTypeVariantTuple>,
        *const tuple<VariantElementOfImplCorpusTypeVariantTuple>,
        *const tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    > for ListImpElementOfImplCorpusTypeTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        __next: *mut __list_node_base<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        __args: *const tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> *mut __list_node<tuple<VariantElementOfImplCorpusTypeVariantTuple>> {
        ListImpElementOfImplCorpusTypeTupleVariantTupleAllocator::__create_node_tuple_3(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    CreateNode<
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    > for ListImpElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut ListNodeBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        __next: *mut ListNodeBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        __args: *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    ) -> *mut ListNodeElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
        ListImpElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::__create_node_tuple_3(
            this, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CreateNode<
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        *mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    > for ListImpElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
        __next: *mut __list_node_base<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
        __args: *mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    ) -> *mut __list_node<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
        ListImpElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::__create_node_tuple_move(
            this, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CreateNode<
        tuple<VariantElementOfImplCorpusTypeVariantTuple>,
        *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
        tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    > for ListImpElementOfImplCorpusTypeTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        __next: *mut __list_node_base<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        __args: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> *mut __list_node<tuple<VariantElementOfImplCorpusTypeVariantTuple>> {
        ListImpElementOfImplCorpusTypeTupleVariantTupleAllocator::__create_node_tuple_move(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    CreateNode<
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    > for ListImpElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut ListNodeBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        __next: *mut ListNodeBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        __args: *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    ) -> *mut ListNodeElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
        ListImpElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::__create_node_tuple_move(
            this, __prev, __next, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, T, U>
    for ListImpU8TupleListTupleAllocator
where
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8:
        ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
        __next: *mut __list_node_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
        __args: T,
    ) -> *mut __list_node<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> {
        ListImpU8TupleListTupleAllocator::__create_node_tuple::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<TupleCopyableAnyStringBasicString, T, U> for ListImpString
where
    TupleCopyableAnyStringBasicString: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleCopyableAnyStringBasicString>,
        __next: *mut __list_node_base<TupleCopyableAnyStringBasicString>,
        __args: T,
    ) -> *mut __list_node<TupleCopyableAnyStringBasicString> {
        ListImpString::__create_node_tuple::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CreateNode<TupleBoolElementOfImplCorpusType, T, U> for ListImpVariant
where
    TupleBoolElementOfImplCorpusType: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<TupleBoolElementOfImplCorpusType>,
        __next: *mut __list_node_base<TupleBoolElementOfImplCorpusType>,
        __args: T,
    ) -> *mut __list_node<TupleBoolElementOfImplCorpusType> {
        ListImpVariant::__create_node_tuple::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "unittests")]
impl CreateNode<usize, *mut usize, usize> for __list_imp<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *mut usize,
    ) -> *mut __list_node<usize> {
        __list_imp::<usize, StrongRootAllocatorUsize>::__create_node_usize(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode_2<ControlEquivalenceBracket, *const ControlEquivalenceBracket> for ListImpControlEquivalenceBracket {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<ControlEquivalenceBracket>,
        __next: *mut __list_node_base<ControlEquivalenceBracket>,
        __args: *const ControlEquivalenceBracket,
    ) -> *mut __list_node<ControlEquivalenceBracket> {
        ListImpControlEquivalenceBracket::__create_node(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode_3<BytecodeLabel, BytecodeLabel, BytecodeLabel> for ListImpBytecodeLabel {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<BytecodeLabel>,
        __next: *mut __list_node_base<BytecodeLabel>,
        __args: *mut BytecodeLabel,
    ) -> *mut __list_node<BytecodeLabel> {
        ListImpBytecodeLabel::__create_node(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CreateNode_3<BFEntry, *mut T, *mut *mut T> for ListImpBFEntry {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<BFEntry>,
        __next: *mut __list_node_base<BFEntry>,
        __args: *mut *mut T,
    ) -> *mut __list_node<BFEntry> {
        ListImpBFEntry::__create_node::<T>(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode_2<*mut Lookaround, *const *mut Lookaround> for ListImpLookaround {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<*mut Lookaround>,
        __next: *mut __list_node_base<*mut Lookaround>,
        __args: *const *mut Lookaround,
    ) -> *mut __list_node<*mut Lookaround> {
        ListImpLookaround::__create_node(this, __prev, __next, __args)
    }
}

#[cfg(feature = "v8")]
impl CreateNode_4<DebugSideTableBuilderEntryBuilder, *const i32, i32, VectorEntryValue, *const i32, VectorEntryValue>
    for ListImpEntryBuilder
{
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<DebugSideTableBuilderEntryBuilder>,
        __next: *mut __list_node_base<DebugSideTableBuilderEntryBuilder>,
        __args: *const i32,
        __args_4: *mut i32,
        __args_5: *mut VectorEntryValue,
    ) -> *mut __list_node<DebugSideTableBuilderEntryBuilder> {
        ListImpEntryBuilder::__create_node_entry_builder(this, __prev, __next, __args, __args_4, __args_5)
    }
}

#[cfg(feature = "unittests")]
impl CreateNode_4<JumpTableRunner, *mut *mut Isolate, usize, i32, *mut Isolate, *mut i32> for ListImpJumpTableRunner {
    #[inline(always)]
    unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTableRunner>,
        __next: *mut __list_node_base<JumpTableRunner>,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
    ) -> *mut __list_node<JumpTableRunner> {
        ListImpJumpTableRunner::__create_node_jump_table_runner(this, __prev, __next, __args, __args_4, __args_5)
    }
}

pub trait DeleteNode<_Tp>: Sized {
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>);
}

pub trait DeleteNode_2<_Tp>: Sized {
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<_Tp>);
}

#[cfg(feature = "unittests")]
impl DeleteNode<CopyableAny> for ListImpCopyableAny {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<CopyableAny>) {
        ListImpCopyableAny::__delete_node(this, __node)
    }
}

#[cfg(feature = "v8")]
impl DeleteNode<shared_ptr<AsyncStackTrace>> for ListImpAsyncStackTrace {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<shared_ptr<AsyncStackTrace>>) {
        ListImpAsyncStackTrace::__delete_node(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> for ListImpU8TupleListTupleAllocator {
    #[inline(always)]
    unsafe fn __delete_node(
        this: *mut Self,
        __node: *mut __list_node<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
    ) {
        ListImpU8TupleListTupleAllocator::__delete_node(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<TupleCopyableAnyStringBasicString> for ListImpString {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<TupleCopyableAnyStringBasicString>) {
        ListImpString::__delete_node(this, __node)
    }
}

impl DeleteNode<VectorU16Allocator> for ListImpU16 {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<VectorU16Allocator>) {
        ListImpU16::__delete_node(this, __node)
    }
}

#[cfg(feature = "v8")]
impl DeleteNode<MemoryMeasurementRequest> for ListImpMemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<MemoryMeasurementRequest>) {
        ListImpMemoryMeasurementRequest::__delete_node(this, __node)
    }
}

#[cfg(feature = "builtins")]
impl DeleteNode<CodeAssemblerLabel> for ListImpCodeAssemblerLabel {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<CodeAssemblerLabel>) {
        ListImpCodeAssemblerLabel::__delete_node(this, __node)
    }
}

#[cfg(feature = "v8")]
impl DeleteNode<DebugSideTableBuilderEntryBuilder> for ListImpEntryBuilder {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<DebugSideTableBuilderEntryBuilder>) {
        ListImpEntryBuilder::__delete_node(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode_2<i32> for ListImpI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<i32>) {
        ListImpI32RecyclingZoneAllocator::__delete_node(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<pair<UniquePtrTask, TimeTicks>> for ListImpTask {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut ListNodeTask) {
        ListImpTask::__delete_node_task(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<TupleBoolElementOfImplCorpusType> for ListImpVariant {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<TupleBoolElementOfImplCorpusType>) {
        ListImpVariant::__delete_node_tuple(this, __node)
    }
}

#[cfg(feature = "v8")]
impl DeleteNode_2<BFEntry> for ListImpBFEntry {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<BFEntry>) {
        ListImpBFEntry::__delete_node(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<JumpTablePatcher> for ListImpJumpTablePatcher {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<JumpTablePatcher>) {
        ListImpJumpTablePatcher::__delete_node_jump_table_patcher(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<JumpTableRunner> for ListImpJumpTableRunner {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<JumpTableRunner>) {
        ListImpJumpTableRunner::__delete_node_jump_table_runner(this, __node)
    }
}

#[cfg(feature = "unittests")]
impl DeleteNode<ThreadWithNewIsolate> for ListImpThreadWithNewIsolate {
    #[inline(always)]
    unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<ThreadWithNewIsolate>) {
        ListImpThreadWithNewIsolate::__delete_node_thread_with_new_isolate(this, __node)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list<_Tp, _Alloc> {
    pub base: __list_imp<_Tp, _Alloc>,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type ListCopyableAny = list<CopyableAny, allocator<CopyableAny>>;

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
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::begin(this as *mut __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::begin_const(this as *const __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::end(this as *mut __list_imp<_Tp, allocator<_Tp>>)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<_Tp> {
        __list_imp::<_Tp, allocator<_Tp>>::end_const(this as *const __list_imp<_Tp, allocator<_Tp>>)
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
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while ne_list_const_iterator::<_Tp>(i, e) {
            Self::push_back(this, i.deref());
            __list_const_iterator::<_Tp>::inc(&raw mut i);
        }
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn construct_copy_tuple_list(this: *mut Self, __c: *const Self)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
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
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while ne_list_const_iterator::<_Tp>(i, e) {
            Self::push_back_tuple(this, i.deref());
            __list_const_iterator::<_Tp>::inc(&raw mut i);
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __c: *mut Self) {
        __list_imp::<_Tp, allocator<_Tp>>::construct_from___list_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            *(&raw mut (*__c).base.__end as *mut allocator<__list_node<_Tp>>),
        );
        Self::splice(this, __list_const_iterator::<_Tp>::from___list_iterator(Self::end(this)), __c);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __c: *mut Self) -> *mut Self
    where
        Self: Clear,
    {
        Self::__move_assign(this, __c, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>)
    where
        Self: Clear,
    {
        <Self as Clear>::clear(this);
        __list_imp::<_Tp, allocator<_Tp>>::__move_assign_alloc(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            __c as *mut __list_imp<_Tp, allocator<_Tp>>,
        );
        Self::splice(this, __list_const_iterator::<_Tp>::from___list_iterator(Self::end(this)), __c);
    }

    pub unsafe fn push_back(this: *mut Self, __x: *const _Tp)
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

    #[cfg(feature = "unittests")]
    pub unsafe fn push_back_tuple(this: *mut Self, __x: *const _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
    {
        let node = __list_imp::<_Tp, allocator<_Tp>>::__create_node_tuple_2(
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
    pub unsafe fn push_back_move_move(this: *mut Self, __x: *mut _Tp)
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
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
        __list_imp<_Tp, allocator<_Tp>>: CreateNode_4<_Tp, T, _Args1, U, _Args0, _Args2>,
    {
        let node = <__list_imp<_Tp, allocator<_Tp>> as CreateNode_4<_Tp, T, _Args1, U, _Args0, _Args2>>::__create_node(
            this as *mut __list_imp<_Tp, allocator<_Tp>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<_Tp>>(),
            __args,
            __args_2,
            __args_3,
        );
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
    pub unsafe fn insert_tuple___list_const_iterator(
        this: *mut Self,
        __p: __list_const_iterator<_Tp>,
        __x: *mut _Tp,
    ) -> __list_iterator<_Tp>
    where
        __allocation_guard<allocator<__list_node<_Tp>>, __list_node<_Tp>>: rt::Destroy,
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
        rt::check!(ne_list_const_iterator::<_Tp>(__p, __list_const_iterator::<_Tp>::from___list_iterator(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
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
        rt::check!(ne_list_const_iterator::<_Tp>(__p, __list_const_iterator::<_Tp>::from___list_iterator(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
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

pub type ListElementOfImplCorpusTypeAllocator = list<ElementOfImplCorpusType, allocator<usize>>;

pub type ListI32Allocator = list<i32, allocator<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct list_2<_Tp, _Alloc, T> {
    pub base: __list_imp_2<_Tp, _Alloc, T>,
    pub _of: std::marker::PhantomData<(_Tp, _Alloc)>,
}

#[cfg(feature = "unittests")]
pub type ListI32RecyclingZoneAllocator =
    list_2<i32, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__list_node<i32>>>;

impl<_Tp: Copy, _Alloc: Copy, T: Copy> list_2<_Tp, _Alloc, T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __list_imp_2<_Tp, _Alloc, T>: DeleteNode_2<_Tp>,
    {
        __list_imp_2::<_Tp, _Alloc, T>::destroy_2(this as *mut __list_imp_2<_Tp, _Alloc, T>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: _Alloc)
    where
        T: code_memory_access::New<_Alloc, _Tp>,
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
        __list_imp_2<_Tp, _Alloc, T>: CreateNode_2<_Tp, *const _Tp>,
    {
        let node = <__list_imp_2<_Tp, _Alloc, T> as CreateNode_2<_Tp, *const _Tp>>::__create_node(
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
pub type ListZoneIntAllocator = list_2<i32, ZoneAllocator<i32>, ZoneAllocator<__list_node<i32>>>;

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
        __list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>>: CreateNode_3<_Tp, T, _Args0>,
    {
        let node = <__list_imp_2<_Tp, ZoneAllocator<_Tp>, ZoneAllocator<__list_node<_Tp>>> as CreateNode_3<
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

pub type ListI8PairAllocator = list<pair<i8, *const i8>, AllocatorI8PairStr>;

pub type ListTask = list<pair<UniquePtrTask, TimeTicks>, AllocatorTask>;

#[cfg(feature = "v8")]
pub type ListAsyncStackTrace = list<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

pub type ListI8TupleAllocator = list<tuple<i8>, allocator<tuple<i8>>>;

pub type ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType = list<
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    allocator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
>;

pub type ListElementOfImplCorpusTypeTupleAllocatorU8 =
    list<tuple_2<ElementOfImplCorpusType, u8>, AllocatorElementOfImplCorpusTypeTupleU8>;

pub type ListU8TupleListTupleAllocator = list<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
>;

#[cfg(feature = "unittests")]
pub type ListString = list<TupleCopyableAnyStringBasicString, allocator<TupleCopyableAnyStringBasicString>>;

#[cfg(feature = "unittests")]
pub type ListI8VariantTupleAllocator =
    list<tuple<VariantElementOfImplCorpusTypeI8>, allocator<tuple<VariantElementOfImplCorpusTypeI8>>>;

#[cfg(feature = "unittests")]
pub type ListElementOfImplCorpusTypeTupleVariantTupleAllocator = list<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    allocator<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
>;

#[cfg(feature = "unittests")]
pub type ListVariant = list<TupleBoolElementOfImplCorpusType, allocator<TupleBoolElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator = list<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    AllocatorElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

pub type ListU8TupleAllocator = list<tuple_2<u8, ElementOfImplCorpusType>, AllocatorU8Tuple>;

#[cfg(feature = "v8")]
pub type ListBasicBlockProfilerData = list<UniquePtrBasicBlockProfilerData, allocator<UniquePtrBasicBlockProfilerData>>;

pub type ListU16 = list<VectorU16Allocator, allocator<VectorU16Allocator>>;

#[cfg(feature = "v8")]
pub type ListU32 = list_2<u32, ZoneAllocator<u32>, ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type ListMemoryMeasurementRequest = list<MemoryMeasurementRequest, allocator<MemoryMeasurementRequest>>;

#[cfg(feature = "mksnapshot")]
pub type ListRootIndex = list<RootIndex, allocator<RootIndex>>;

#[cfg(feature = "builtins")]
pub type ListCodeAssemblerLabel = list<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>;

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

#[cfg(feature = "torque_base")]
pub type ListBlock = list<Block, allocator<Block>>;

#[cfg(feature = "v8")]
pub type ListEntryBuilder = list<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>;

#[cfg(feature = "unittests")]
pub type ListJumpTablePatcher = list<JumpTablePatcher, allocator<JumpTablePatcher>>;

#[cfg(feature = "unittests")]
pub type ListJumpTableRunner = list<JumpTableRunner, allocator<JumpTableRunner>>;

#[cfg(feature = "unittests")]
pub type ListThreadWithNewIsolate = list<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>;

impl<_Tp: Copy> Destroy<(), (), (), 0, 0, 0> for list<_Tp, allocator<_Tp>>
where
    __list_imp<_Tp, allocator<_Tp>>: DeleteNode<_Tp>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { list::<_Tp, allocator<_Tp>>::destroy_2(this) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ListTuple::destroy(this) }
}

impl<_Tp: Copy> Construct for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { list::<_Tp, allocator<_Tp>>::construct(this) }
}

#[cfg(feature = "unittests")]
impl Construct for ListTuple {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ListTuple::construct(this) }
}

impl<_Tp: Copy> Size for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { list::<_Tp, allocator<_Tp>>::size(this) }
}

#[cfg(feature = "unittests")]
impl Size for ListTuple {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { ListTuple::size(this) }
}

impl<_Tp: Copy> small_vector::Begin<*mut list<_Tp, allocator<_Tp>>, __list_iterator<_Tp>>
    for list<_Tp, allocator<_Tp>>
{
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __list_iterator<_Tp> { list::<_Tp, allocator<_Tp>>::begin(this) }
}

#[cfg(feature = "unittests")]
impl small_vector::Begin<*mut ListTuple, __list_iterator<VariantTupleListTupleVariantTupleListTuple>> for ListTuple {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListTuple::begin(this)
    }
}

pub trait Begin<_Tp>: Sized {
    unsafe fn begin(this: *const Self) -> __list_const_iterator<_Tp>;
}

impl<_Tp: Copy> Begin<_Tp> for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __list_const_iterator<_Tp> { list::<_Tp, allocator<_Tp>>::begin_const(this) }
}

#[cfg(feature = "unittests")]
impl Begin<VariantTupleListTupleVariantTupleListTuple> for ListTuple {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __list_const_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListTuple::begin_const(this)
    }
}

pub trait End<_Tp>: Sized {
    unsafe fn end(this: *mut Self) -> __list_iterator<_Tp>;
}

impl<_Tp: Copy> End<_Tp> for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __list_iterator<_Tp> { list::<_Tp, allocator<_Tp>>::end(this) }
}

#[cfg(feature = "unittests")]
impl End<VariantTupleListTupleVariantTupleListTuple> for ListTuple {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListTuple::end(this)
    }
}

pub trait End_2<_Tp>: Sized {
    unsafe fn end(this: *const Self) -> __list_const_iterator<_Tp>;
}

impl<_Tp: Copy> End_2<_Tp> for list<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __list_const_iterator<_Tp> { list::<_Tp, allocator<_Tp>>::end_const(this) }
}

#[cfg(feature = "unittests")]
impl End_2<VariantTupleListTupleVariantTupleListTuple> for ListTuple {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __list_const_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListTuple::end_const(this)
    }
}

pub trait Clear: Sized {
    unsafe fn clear(this: *mut Self);
}

#[cfg(feature = "v8")]
impl Clear for ListAsyncStackTrace {
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { ListAsyncStackTrace::clear(this) }
}

#[cfg(feature = "v8")]
impl Clear for ListMemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { ListMemoryMeasurementRequest::clear(this) }
}

#[cfg(feature = "torque_base")]
impl Clear for ListBlock {
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { ListBlock::clear_block(this) }
}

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

    pub unsafe fn push_back_move(this: *mut Self, __x: *mut _Tp)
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
impl ConstructCopy<*const ListCopyableAny, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListCopyableAny {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) { ListCopyableAny::construct_copy(this, __c) }
}

#[cfg(feature = "unittests")]
impl
    ConstructCopy<
        *const ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::construct_copy(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListU8TupleListTupleAllocator, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ListU8TupleListTupleAllocator
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListU8TupleListTupleAllocator::construct_copy(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListString, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListString {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) { ListString::construct_copy(this, __c) }
}

#[cfg(feature = "unittests")]
impl
    ConstructCopy<
        *const ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for ListElementOfImplCorpusTypeTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator::construct_copy(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListVariant, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListVariant {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) { ListVariant::construct_copy(this, __c) }
}

#[cfg(feature = "unittests")]
impl
    ConstructCopy<
        *const ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::construct_copy(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListElementOfImplCorpusTypeAllocator, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ListElementOfImplCorpusTypeAllocator
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListElementOfImplCorpusTypeAllocator::construct_copy_element_of_impl_corpus_type(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListI32Allocator, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListI32Allocator {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) { ListI32Allocator::construct_copy_i32(this, __c) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListI8TupleAllocator, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListI8TupleAllocator {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListI8TupleAllocator::construct_copy_tuple_list(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListElementOfImplCorpusTypeTupleAllocatorU8, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ListElementOfImplCorpusTypeTupleAllocatorU8
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListElementOfImplCorpusTypeTupleAllocatorU8::construct_copy_tuple_list(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListI8VariantTupleAllocator, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ListI8VariantTupleAllocator
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListI8VariantTupleAllocator::construct_copy_tuple_list(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListU8TupleAllocator, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListU8TupleAllocator {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListU8TupleAllocator::construct_copy_tuple_list(this, __c)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const ListTuple, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListTuple {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *const Self) { ListTuple::construct_copy(this, __c) }
}

impl<_Tp: Copy> ConstructCopy<*mut list<_Tp, allocator<_Tp>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for list<_Tp, allocator<_Tp>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *mut Self) { list::<_Tp, allocator<_Tp>>::construct_move(this, __c) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*mut ListTuple, 0, (), (), (), (), (), (), (), (), (), (), 0> for ListTuple {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __c: *mut Self) { ListTuple::construct_move(this, __c) }
}

pub trait PushBack<_Tp>: Sized {
    unsafe fn push_back(this: *mut Self, __x: *mut _Tp);
}

impl<_Tp: Copy, _Alloc: Copy> PushBack<_Tp> for list<_Tp, _Alloc>
where
    __list_imp<_Tp, _Alloc>: CreateNode<_Tp, *mut _Tp, _Tp>,
{
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __x: *mut _Tp) { list::<_Tp, _Alloc>::push_back_move(this, __x) }
}

#[cfg(feature = "unittests")]
impl PushBack<VariantTupleListTupleVariantTupleListTuple> for ListTuple {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __x: *mut VariantTupleListTupleVariantTupleListTuple) {
        ListTuple::push_back_move(this, __x)
    }
}

#[cfg(feature = "unittests")]
impl ListThreadWithNewIsolate {
    pub unsafe fn emplace_back_test_body_closure<_Args0: Copy>(
        this: *mut Self,
        __args: *mut _Args0,
    ) -> *mut ThreadWithNewIsolate
    where
        _Args0: rt::Destroy + NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: Construct_12<_Args0>,
    {
        let node = ListImpThreadWithNewIsolate::__create_node_test_body_closure::<_Args0>(
            this as *mut ListImpThreadWithNewIsolate,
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

pub trait Insert<_Tp>: Sized {
    unsafe fn insert(this: *mut Self, __p: __list_const_iterator<_Tp>, __x: *mut _Tp) -> __list_iterator<_Tp>;
}

#[cfg(feature = "unittests")]
impl Insert<CopyableAny> for ListCopyableAny {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<CopyableAny>,
        __x: *mut CopyableAny,
    ) -> __list_iterator<CopyableAny> {
        ListCopyableAny::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>
    for ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
        __x: *mut TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    ) -> __list_iterator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> for ListU8TupleListTupleAllocator {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
        __x: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    ) -> __list_iterator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> {
        ListU8TupleListTupleAllocator::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<TupleCopyableAnyStringBasicString> for ListString {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<TupleCopyableAnyStringBasicString>,
        __x: *mut TupleCopyableAnyStringBasicString,
    ) -> __list_iterator<TupleCopyableAnyStringBasicString> {
        ListString::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<tuple<VariantElementOfImplCorpusTypeVariantTuple>>
    for ListElementOfImplCorpusTypeTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        __x: *mut tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) -> __list_iterator<tuple<VariantElementOfImplCorpusTypeVariantTuple>> {
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<TupleBoolElementOfImplCorpusType> for ListVariant {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<TupleBoolElementOfImplCorpusType>,
        __x: *mut TupleBoolElementOfImplCorpusType,
    ) -> __list_iterator<TupleBoolElementOfImplCorpusType> {
        ListVariant::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>
    for ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: ListConstIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        __x: *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    ) -> ListIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::insert(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<ElementOfImplCorpusType> for ListElementOfImplCorpusTypeAllocator {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<ElementOfImplCorpusType>,
        __x: *mut ElementOfImplCorpusType,
    ) -> __list_iterator<ElementOfImplCorpusType> {
        ListElementOfImplCorpusTypeAllocator::insert_element_of_impl_corpus_type(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<tuple<i8>> for ListI8TupleAllocator {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<tuple<i8>>,
        __x: *mut tuple<i8>,
    ) -> __list_iterator<tuple<i8>> {
        ListI8TupleAllocator::insert_tuple___list_const_iterator(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<tuple_2<ElementOfImplCorpusType, u8>> for ListElementOfImplCorpusTypeTupleAllocatorU8 {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: ListConstIteratorElementOfImplCorpusTypeTuple,
        __x: *mut tuple_2<ElementOfImplCorpusType, u8>,
    ) -> ListIteratorElementOfImplCorpusTypeTuple {
        ListElementOfImplCorpusTypeTupleAllocatorU8::insert_tuple___list_const_iterator(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<tuple<VariantElementOfImplCorpusTypeI8>> for ListI8VariantTupleAllocator {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<tuple<VariantElementOfImplCorpusTypeI8>>,
        __x: *mut tuple<VariantElementOfImplCorpusTypeI8>,
    ) -> __list_iterator<tuple<VariantElementOfImplCorpusTypeI8>> {
        ListI8VariantTupleAllocator::insert_tuple___list_const_iterator(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<tuple_2<u8, ElementOfImplCorpusType>> for ListU8TupleAllocator {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: ListConstIteratorU8,
        __x: *mut tuple_2<u8, ElementOfImplCorpusType>,
    ) -> ListIteratorU8 {
        ListU8TupleAllocator::insert_tuple___list_const_iterator(this, __p, __x)
    }
}

#[cfg(feature = "unittests")]
impl Insert<VariantTupleListTupleVariantTupleListTuple> for ListTuple {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<VariantTupleListTupleVariantTupleListTuple>,
        __x: *mut VariantTupleListTupleVariantTupleListTuple,
    ) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListTuple::insert(this, __p, __x)
    }
}

pub trait Erase<_Tp>: Sized {
    unsafe fn erase(this: *mut Self, __p: __list_const_iterator<_Tp>) -> __list_iterator<_Tp>;
}

#[cfg(feature = "unittests")]
impl Erase<CopyableAny> for ListCopyableAny {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: __list_const_iterator<CopyableAny>) -> __list_iterator<CopyableAny> {
        ListCopyableAny::erase_2(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Erase<pair<UniquePtrTask, TimeTicks>> for ListTask {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: ListConstIteratorTask) -> ListIteratorTask { ListTask::erase_2(this, __p) }
}

#[cfg(feature = "unittests")]
impl Erase<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> for ListU8TupleListTupleAllocator {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
    ) -> __list_iterator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> {
        ListU8TupleListTupleAllocator::erase_2(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Erase<TupleCopyableAnyStringBasicString> for ListString {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<TupleCopyableAnyStringBasicString>,
    ) -> __list_iterator<TupleCopyableAnyStringBasicString> {
        ListString::erase_2(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Erase<TupleBoolElementOfImplCorpusType> for ListVariant {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<TupleBoolElementOfImplCorpusType>,
    ) -> __list_iterator<TupleBoolElementOfImplCorpusType> {
        ListVariant::erase_2(this, __p)
    }
}

impl Erase<ElementOfImplCorpusType> for ListElementOfImplCorpusTypeAllocator {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<ElementOfImplCorpusType>,
    ) -> __list_iterator<ElementOfImplCorpusType> {
        ListElementOfImplCorpusTypeAllocator::erase(this, __p)
    }
}

impl Erase<i32> for ListI32Allocator {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: __list_const_iterator<i32>) -> __list_iterator<i32> {
        ListI32Allocator::erase(this, __p)
    }
}

impl<T: Copy> Erase<tuple<T>> for list<tuple<T>, allocator<tuple<T>>> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: __list_const_iterator<tuple<T>>) -> __list_iterator<tuple<T>> {
        list::<tuple<T>, allocator<tuple<T>>>::erase(this, __p)
    }
}

impl Erase<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>
    for ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
    ) -> __list_iterator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::erase(this, __p)
    }
}

impl Erase<tuple_2<ElementOfImplCorpusType, u8>> for ListElementOfImplCorpusTypeTupleAllocatorU8 {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: ListConstIteratorElementOfImplCorpusTypeTuple,
    ) -> ListIteratorElementOfImplCorpusTypeTuple {
        ListElementOfImplCorpusTypeTupleAllocatorU8::erase(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Erase<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>
    for ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator
{
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: ListConstIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
    ) -> ListIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::erase(this, __p)
    }
}

impl Erase<tuple_2<u8, ElementOfImplCorpusType>> for ListU8TupleAllocator {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: ListConstIteratorU8) -> ListIteratorU8 {
        ListU8TupleAllocator::erase(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Erase<VariantTupleListTupleVariantTupleListTuple> for ListTuple {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<VariantTupleListTupleVariantTupleListTuple>,
    ) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListTuple::erase(this, __p)
    }
}
